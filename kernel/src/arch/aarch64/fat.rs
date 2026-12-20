//! Minimal read-only FAT12/16/32 reader for the AArch64 bring-up path.
//!
//! It is used to locate and read the user test ELF from the UEFI ESP, which
//! QEMU exposes as a virtio-blk device. Only 512-byte sectors, short (8.3)
//! names, and the root directory are supported - enough to prove that the
//! kernel loads an external binary from disk instead of an embedded blob.

pub(crate) trait SectorReader {
    fn read_sector(&mut self, lba: u64, out: &mut [u8; 512]) -> bool;
}

pub(crate) const SECTOR_SIZE: usize = 512;
const DIR_ENTRY_SIZE: usize = 32;

#[derive(Clone, Copy)]
pub(crate) struct FatVolume {
    fat_start: u64,
    root_start: u64,
    root_sectors: u64,
    root_cluster: u32,
    data_start: u64,
    sectors_per_cluster: u64,
    fat_type: u8,
    cluster_count: u32,
}

fn read_u16(sector: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([sector[offset], sector[offset + 1]])
}

fn read_u32(sector: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        sector[offset],
        sector[offset + 1],
        sector[offset + 2],
        sector[offset + 3],
    ])
}

struct Bpb {
    sectors_per_cluster: u64,
    reserved: u64,
    fat_count: u64,
    root_entries: u64,
    total_sectors: u64,
    fat_size: u64,
    root_cluster: u32,
}

fn parse_bpb(sector: &[u8; SECTOR_SIZE]) -> Option<Bpb> {
    if read_u16(sector, 11) as usize != SECTOR_SIZE {
        return None;
    }
    let sectors_per_cluster = sector[13] as u64;
    let reserved = read_u16(sector, 14) as u64;
    let fat_count = sector[16] as u64;
    let root_entries = read_u16(sector, 17) as u64;
    let total16 = read_u16(sector, 19) as u64;
    let fat16 = read_u16(sector, 22) as u64;
    let total32 = read_u32(sector, 32) as u64;
    let fat32 = read_u32(sector, 36) as u64;
    let root_cluster = read_u32(sector, 44);
    let total_sectors = if total16 != 0 { total16 } else { total32 };
    let fat_size = if fat16 != 0 { fat16 } else { fat32 };
    if sectors_per_cluster == 0
        || reserved == 0
        || fat_count == 0
        || total_sectors == 0
        || fat_size == 0
    {
        return None;
    }
    Some(Bpb {
        sectors_per_cluster,
        reserved,
        fat_count,
        root_entries,
        total_sectors,
        fat_size,
        root_cluster,
    })
}

impl FatVolume {
    /// Mounts a FAT volume, resolving an MBR partition table at LBA 0 when
    /// present, or returns `None` when no supported FAT BPB is found.
    pub(crate) fn mount<R: SectorReader>(reader: &mut R) -> Option<Self> {
        let mut sector = [0u8; SECTOR_SIZE];
        if !reader.read_sector(0, &mut sector) {
            return None;
        }
        let mut base_lba = 0u64;
        let mut bpb = parse_bpb(&sector);
        if bpb.is_none() && sector[510] == 0x55 && sector[511] == 0xaa {
            // MBR: try each partition entry's first sector.
            for index in 0..4usize {
                let entry = 446 + index * 16;
                let lba = read_u32(&sector, entry + 8) as u64;
                if lba == 0 {
                    continue;
                }
                if !reader.read_sector(lba, &mut sector) {
                    continue;
                }
                if let Some(parsed) = parse_bpb(&sector) {
                    base_lba = lba;
                    bpb = Some(parsed);
                    break;
                }
            }
        }
        let bpb = bpb?;
        let root_sectors = (bpb.root_entries * DIR_ENTRY_SIZE as u64 + SECTOR_SIZE as u64 - 1)
            / SECTOR_SIZE as u64;
        let data_start = bpb.reserved + bpb.fat_count * bpb.fat_size + root_sectors;
        if data_start >= bpb.total_sectors {
            return None;
        }
        let cluster_count = ((bpb.total_sectors - data_start) / bpb.sectors_per_cluster) as u32;
        let fat_type = if cluster_count < 4085 {
            12
        } else if cluster_count < 65525 {
            16
        } else {
            32
        };
        if fat_type == 32 && bpb.root_entries != 0 {
            return None;
        }
        Some(Self {
            fat_start: base_lba + bpb.reserved,
            root_start: base_lba + bpb.reserved + bpb.fat_count * bpb.fat_size,
            root_sectors,
            root_cluster: if bpb.root_cluster == 0 {
                2
            } else {
                bpb.root_cluster
            },
            data_start: base_lba + data_start,
            sectors_per_cluster: bpb.sectors_per_cluster,
            fat_type,
            cluster_count,
        })
    }

    pub(crate) fn fat_type(&self) -> u8 {
        self.fat_type
    }

    fn next_cluster<R: SectorReader>(&mut self, reader: &mut R, cluster: u32) -> Option<u32> {
        if cluster < 2 || cluster > self.cluster_count + 1 {
            return None;
        }
        let entry_bytes = match self.fat_type {
            12 => (cluster as u64) + (cluster as u64) / 2,
            16 => (cluster as u64) * 2,
            _ => (cluster as u64) * 4,
        };
        let sector = self.fat_start + entry_bytes / SECTOR_SIZE as u64;
        let offset = (entry_bytes % SECTOR_SIZE as u64) as usize;
        let mut data = [0u8; SECTOR_SIZE];
        if !reader.read_sector(sector, &mut data) {
            return None;
        }
        let value = match self.fat_type {
            12 => {
                let word = data[offset] as u32 | (data[offset + 1] as u32) << 8;
                if cluster & 1 == 0 {
                    word & 0x0fff
                } else {
                    (word >> 4) & 0x0fff
                }
            }
            16 => read_u16(&data, offset) as u32,
            _ => read_u32(&data, offset) & 0x0fff_ffff,
        };
        let end = match self.fat_type {
            12 => 0xff8,
            16 => 0xfff8,
            _ => 0x0fff_fff8,
        };
        let bad = match self.fat_type {
            12 => 0xff7,
            16 => 0xfff7,
            _ => 0x0fff_fff7,
        };
        if value >= end || value == bad || value < 2 {
            return None;
        }
        Some(value)
    }

    /// Finds a short 8.3 name in the root directory.
    pub(crate) fn find_file<R: SectorReader>(
        &mut self,
        reader: &mut R,
        name: &[u8; 11],
    ) -> Option<(u32, u32)> {
        let mut sector = [0u8; SECTOR_SIZE];
        if self.fat_type == 32 {
            let mut cluster = self.root_cluster;
            loop {
                let first = self.data_start + (cluster as u64 - 2) * self.sectors_per_cluster;
                for index in 0..self.sectors_per_cluster {
                    if !reader.read_sector(first + index, &mut sector) {
                        return None;
                    }
                    if let Some(found) = self.scan_directory_sector(&sector, name) {
                        return Some(found);
                    }
                }
                cluster = self.next_cluster(reader, cluster)?;
            }
        }
        for index in 0..self.root_sectors {
            if !reader.read_sector(self.root_start + index, &mut sector) {
                return None;
            }
            if let Some(found) = self.scan_directory_sector(&sector, name) {
                return Some(found);
            }
        }
        None
    }

    fn scan_directory_sector(
        &self,
        sector: &[u8; SECTOR_SIZE],
        name: &[u8; 11],
    ) -> Option<(u32, u32)> {
        for entry in sector.chunks_exact(DIR_ENTRY_SIZE) {
            if entry[0] == 0x00 {
                return None;
            }
            if entry[0] == 0xe5 {
                continue;
            }
            let attributes = entry[11];
            if attributes & 0x3f == 0x0f || attributes & 0x08 != 0 {
                continue;
            }
            let mut matches = true;
            for index in 0..11 {
                if entry[index].to_ascii_uppercase() != name[index].to_ascii_uppercase() {
                    matches = false;
                    break;
                }
            }
            if !matches {
                continue;
            }
            let low = read_u16(entry, 26) as u32;
            let cluster = if self.fat_type == 32 {
                ((read_u16(entry, 20) as u32) << 16) | low
            } else {
                low
            };
            let size = read_u32(entry, 28);
            if cluster < 2 || size == 0 {
                return None;
            }
            return Some((cluster, size));
        }
        None
    }

    /// Reads `size` bytes from a cluster chain into `output`.
    pub(crate) fn read_file<R: SectorReader>(
        &mut self,
        reader: &mut R,
        first_cluster: u32,
        size: u32,
        output: &mut [u8],
    ) -> Option<usize> {
        let size = size as usize;
        if size > output.len() {
            return None;
        }
        let mut copied = 0usize;
        let mut cluster = first_cluster;
        let mut sector = [0u8; SECTOR_SIZE];
        loop {
            let first = self.data_start + (cluster as u64 - 2) * self.sectors_per_cluster;
            for index in 0..self.sectors_per_cluster {
                if copied == size {
                    return Some(copied);
                }
                if !reader.read_sector(first + index, &mut sector) {
                    return None;
                }
                let take = core::cmp::min(SECTOR_SIZE, size - copied);
                output[copied..copied + take].copy_from_slice(&sector[..take]);
                copied += take;
            }
            if copied == size {
                return Some(copied);
            }
            cluster = self.next_cluster(reader, cluster)?;
        }
    }
}
