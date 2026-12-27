//! Adapter-level Windows graphics counters, opened only by the GPU panel.
use crate::{actions, model::Key};
use std::{
    mem::size_of,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HANDLE, WAIT_TIMEOUT},
    System::Threading::{WaitForSingleObject, PROCESS_QUERY_INFORMATION, PROCESS_SYNCHRONIZE},
};
use windows_sys::{Wdk::Graphics::Direct3D::*, Win32::Foundation::LUID};

pub struct Adapter {
    pub name: String,
    pub engines: Vec<String>,
    luid: LUID,
    segments: u32,
    pub capacity: Option<[u64; 2]>,
}
pub struct Sample {
    pub at: Instant,
    pub ticks: Vec<Option<u64>>,
    /// Resident bytes for the adapter, committed bytes for a single process.
    pub bytes: Option<[u64; 2]>,
}
fn text(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&x| x == 0).unwrap_or(s.len())])
        .trim()
        .to_owned()
}

fn stats(luid: LUID, kind: i32, index: u32) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
    query(luid, kind, index, std::ptr::null_mut())
}
fn query(
    luid: LUID,
    kind: i32,
    index: u32,
    process: HANDLE,
) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
    let mut q = D3DKMT_QUERYSTATISTICS {
        hProcess: process,
        Type: kind,
        AdapterLuid: luid,
        ..Default::default()
    };
    match kind {
        D3DKMT_QUERYSTATISTICS_NODE => {
            q.Anonymous.QueryNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: index }
        }
        D3DKMT_QUERYSTATISTICS_SEGMENT => {
            q.Anonymous.QuerySegment = D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT { SegmentId: index }
        }
        D3DKMT_QUERYSTATISTICS_PROCESS_NODE => {
            q.Anonymous.QueryProcessNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: index }
        }
        D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT => {
            q.Anonymous.QueryProcessSegment =
                D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT { SegmentId: index }
        }
        D3DKMT_QUERYSTATISTICS_ADAPTER => {}
        _ => return None,
    }
    // The WDK binding declares a const input pointer, but the result union
    // is an output parameter. Give Windows writable storage for the call.
    (unsafe { D3DKMTQueryStatistics(&raw mut q) } >= 0).then_some(q.QueryResult)
}
fn info<T>(handle: u32, kind: i32, out: &mut T) -> bool {
    let mut req = D3DKMT_QUERYADAPTERINFO {
        hAdapter: handle,
        Type: kind,
        pPrivateDriverData: std::ptr::from_mut(out).cast(),
        PrivateDriverDataSize: size_of::<T>() as u32,
    };
    unsafe { D3DKMTQueryAdapterInfo(&mut req) >= 0 }
}
fn engine(handle: u32, i: u32) -> String {
    let mut meta = D3DKMT_NODEMETADATA {
        NodeOrdinalAndAdapterIndex: i,
        ..Default::default()
    };
    if info(handle, KMTQAITYPE_NODEMETADATA, &mut meta) {
        let data = meta.NodeData;
        let label = match data.EngineType {
            DXGK_ENGINE_TYPE_3D => "3D",
            DXGK_ENGINE_TYPE_COPY => "Copy",
            DXGK_ENGINE_TYPE_VIDEO_ENCODE => "Video encode",
            DXGK_ENGINE_TYPE_VIDEO_DECODE => "Video decode",
            DXGK_ENGINE_TYPE_VIDEO_PROCESSING => "Video processing",
            DXGK_ENGINE_TYPE_OVERLAY => "Overlay",
            DXGK_ENGINE_TYPE_SCENE_ASSEMBLY => "Scene assembly",
            DXGK_ENGINE_TYPE_CRYPTO => "Crypto",
            _ => {
                let name = data.FriendlyName;
                let label = text(&name);
                if !label.is_empty() {
                    return label;
                }
                "Engine"
            }
        };
        return label.into();
    }
    "Engine".into()
}
fn describe(raw: D3DKMT_ADAPTERINFO) -> Option<Adapter> {
    // D3DKMT_ADAPTERTYPE.SoftwareDevice is bit 2 in d3dkmthk.h.
    let mut kind = D3DKMT_ADAPTERTYPE::default();
    if info(raw.hAdapter, KMTQAITYPE_ADAPTERTYPE, &mut kind)
        && unsafe { kind.Anonymous.Value } & 4 != 0
    {
        return None;
    }
    let luid = raw.AdapterLuid;
    let a = unsafe { stats(luid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0)?.AdapterInformation };
    if !(1..=256).contains(&a.NodeCount) || a.NbSegments > 256 {
        return None;
    }
    let mut names = D3DKMT_ADAPTERREGISTRYINFO::default();
    let mut name = String::new();
    if info(raw.hAdapter, KMTQAITYPE_ADAPTERREGISTRYINFO, &mut names) {
        name = text(&names.AdapterString);
    }
    if name.is_empty() {
        name = format!("Graphics adapter {:08X}", luid.LowPart);
    }
    let mut sizes = D3DKMT_SEGMENTSIZEINFO::default();
    let capacity = info(raw.hAdapter, KMTQAITYPE_GETSEGMENTSIZE, &mut sizes).then(|| {
        [
            sizes
                .DedicatedVideoMemorySize
                .saturating_add(sizes.DedicatedSystemMemorySize),
            sizes.SharedSystemMemorySize,
        ]
    });
    let engines = (0..a.NodeCount)
        .map(|id| engine(raw.hAdapter, id))
        .collect();
    Some(Adapter {
        name,
        luid,
        engines,
        segments: a.NbSegments,
        capacity,
    })
}
pub fn enumerate() -> Vec<Adapter> {
    let mut req = D3DKMT_ENUMADAPTERS2::default();
    if unsafe { D3DKMTEnumAdapters2(&mut req) } < 0 || !(1..=1024).contains(&req.NumAdapters) {
        return vec![];
    }
    let mut list = vec![D3DKMT_ADAPTERINFO::default(); req.NumAdapters as usize];
    req.pAdapters = list.as_mut_ptr();
    if unsafe { D3DKMTEnumAdapters2(&mut req) } < 0 {
        return vec![];
    }
    let mut out = vec![];
    for raw in list.into_iter().take(req.NumAdapters as usize) {
        if let Some(adapter) = describe(raw) {
            out.push(adapter);
        }
        unsafe {
            D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: raw.hAdapter,
            });
        }
    }
    out
}
impl Adapter {
    fn memory(&self, process: HANDLE) -> Option<[u64; 2]> {
        if self.segments == 0 {
            return None;
        }
        let mut bytes = [0u64; 2];
        for i in 0..self.segments {
            let s =
                unsafe { stats(self.luid, D3DKMT_QUERYSTATISTICS_SEGMENT, i)?.SegmentInformation };
            let bucket = usize::from(s.Aperture != 0);
            let value = if process.is_null() {
                s.BytesResident
            } else {
                unsafe {
                    query(
                        self.luid,
                        D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT,
                        i,
                        process,
                    )?
                    .ProcessSegmentInformation
                    .BytesCommitted
                }
            };
            bytes[bucket] = bytes[bucket].checked_add(value)?;
        }
        Some(bytes)
    }
    pub fn sample(&self, key: Option<Key>) -> Result<Sample, &'static str> {
        let handle = key
            .map(|k| actions::verified(k, PROCESS_QUERY_INFORMATION | PROCESS_SYNCHRONIZE))
            .transpose()?;
        let process = handle.as_ref().map_or(std::ptr::null_mut(), |h| h.0);
        let ticks = (0..self.engines.len() as u32)
            .map(|i| {
                let ticks = if process.is_null() {
                    unsafe {
                        stats(self.luid, D3DKMT_QUERYSTATISTICS_NODE, i)?
                            .NodeInformation
                            .GlobalInformation
                            .RunningTime
                    }
                } else {
                    unsafe {
                        query(self.luid, D3DKMT_QUERYSTATISTICS_PROCESS_NODE, i, process)?
                            .ProcessNodeInformation
                            .RunningTime
                    }
                };
                u64::try_from(ticks).ok()
            })
            .collect();
        let data = Sample {
            at: Instant::now(),
            ticks,
            bytes: self.memory(process),
        };
        if !process.is_null() && unsafe { WaitForSingleObject(process, 0) } != WAIT_TIMEOUT {
            return Err("Process exited.");
        }
        Ok(data)
    }
}
pub fn load(old: Option<u64>, new: Option<u64>, elapsed: Duration) -> Option<f64> {
    if !(Duration::from_millis(100)..Duration::from_secs(8)).contains(&elapsed) {
        return None;
    }
    let delta = new?.checked_sub(old?)?;
    Some((delta as f64 / 100_000. / elapsed.as_secs_f64()).min(100.))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_engine_rates() {
        let one = Duration::from_secs(1);
        assert_eq!(load(Some(2), Some(2_500_002), one), Some(25.));
        assert_eq!(load(Some(1), Some(20_000_001), one), Some(100.));
        assert_eq!(load(None, Some(12), one), None);
        assert_eq!(load(Some(100), Some(1), one), None);
        assert_eq!(load(Some(1), Some(2), one * 8), None);
    }
    #[test]
    #[ignore]
    fn live_adapters() {
        let pid = std::process::id();
        let born = crate::collect::times(&crate::collect::open(pid, 0).unwrap())
            .unwrap()
            .0;
        for a in enumerate() {
            let own = a.sample(Some(Key { pid, born })).unwrap();
            eprintln!(
                "Pulse process counters {:?} bytes {:?}",
                own.ticks, own.bytes
            );
            assert!(a
                .sample(Some(Key {
                    pid,
                    born: born + 1
                }))
                .is_err());
        }
        let start = Instant::now();
        let adapters = enumerate();
        eprintln!("{} adapters in {:?}", adapters.len(), start.elapsed());
        for a in adapters {
            let before = a.sample(None).unwrap();
            std::thread::sleep(Duration::from_millis(350));
            let start = Instant::now();
            let after = a.sample(None).unwrap();
            let rates = before
                .ticks
                .iter()
                .zip(&after.ticks)
                .map(|(&old, &new)| load(old, new, after.at - before.at))
                .collect::<Vec<_>>();
            eprintln!(
                "{} {:?} capacity {:?} resident {:?} {:?} in {:?}",
                a.name,
                a.engines,
                a.capacity,
                after.bytes,
                rates,
                start.elapsed()
            );
            assert!(rates.iter().flatten().all(|n| (0.0..=100.0).contains(n)));
        }
    }
}
