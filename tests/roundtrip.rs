//! Sends data through an outlet and receives it with an inlet in the same process.

use lsl::{ChannelFormat, ExPushable, Pullable, Pushable, StreamInfo, StreamInlet, StreamOutlet};

const TIMEOUT: f64 = 20.0;

/// Create a connected outlet/inlet pair.
fn connect(name: &str, channels: u32, format: ChannelFormat) -> (StreamOutlet, StreamInlet) {
    let source_id = format!("{}-{}", name, std::process::id());
    let info =
        StreamInfo::new(name, "Test", channels, lsl::IRREGULAR_RATE, format, &source_id).unwrap();
    let outlet = StreamOutlet::new(&info, 0, 360).unwrap();
    let found = lsl::resolve_byprop("source_id", &source_id, 1, TIMEOUT).unwrap();
    assert_eq!(found.len(), 1, "stream was not found on the network");
    let inlet = StreamInlet::new(&found[0], 360, 0, true).unwrap();
    inlet.open_stream(TIMEOUT).unwrap();
    assert!(outlet.wait_for_consumers(TIMEOUT));
    (outlet, inlet)
}

fn check<T>(name: &str, format: ChannelFormat, sample: Vec<T>)
where
    T: PartialEq + std::fmt::Debug,
    StreamOutlet: ExPushable<Vec<T>>,
    StreamInlet: Pullable<T>,
{
    let (outlet, inlet) = connect(name, sample.len() as u32, format);
    outlet.push_sample_ex(&sample, 123.5, true).unwrap();
    let (received, stamp): (Vec<T>, f64) = inlet.pull_sample(TIMEOUT).unwrap();
    assert_eq!(received, sample);
    assert_eq!(stamp, 123.5);
}

#[test]
fn float32() {
    check("RtFloat32", ChannelFormat::Float32, vec![f32::MIN, -0.5, f32::MAX]);
}

#[test]
fn double64() {
    check("RtDouble64", ChannelFormat::Double64, vec![f64::MIN, -0.5, f64::MAX]);
}

#[test]
fn int8() {
    check("RtInt8", ChannelFormat::Int8, vec![i8::MIN, -1, i8::MAX]);
}

#[test]
fn int16() {
    check("RtInt16", ChannelFormat::Int16, vec![i16::MIN, -1, i16::MAX]);
}

#[test]
fn int32() {
    check("RtInt32", ChannelFormat::Int32, vec![i32::MIN, -1, i32::MAX]);
}

#[test]
fn int64() {
    check("RtInt64", ChannelFormat::Int64, vec![i64::MIN, -1, i64::MAX]);
}

#[test]
fn string() {
    let sample = vec!["".to_string(), "marker".to_string(), "été 脳波".to_string()];
    check("RtString", ChannelFormat::String, sample);
}

#[test]
fn blobs_with_zero_bytes() {
    let (outlet, inlet) = connect("RtBlob", 1, ChannelFormat::String);
    let blob: &[u8] = &[1, 0, 255];
    outlet.push_sample(&vec![blob]).unwrap();
    let (received, _): (Vec<Vec<u8>>, f64) = inlet.pull_sample(TIMEOUT).unwrap();
    assert_eq!(received, vec![blob.to_vec()]);
}

#[test]
fn stamped_chunks() {
    let (outlet, inlet) = connect("RtChunk", 2, ChannelFormat::Int32);
    // an empty chunk must not panic, nor send anything
    outlet.push_chunk_stamped(&Vec::<Vec<i32>>::new(), &vec![]).unwrap();
    let samples = vec![vec![1, 2], vec![3, 4], vec![5, 6]];
    let stamps = vec![10.0, 11.5, 12.0];
    outlet.push_chunk_stamped(&samples, &stamps).unwrap();
    for (sample, stamp) in samples.into_iter().zip(stamps) {
        assert_eq!(inlet.pull_sample(TIMEOUT).unwrap(), (sample, stamp));
    }
}

#[test]
fn inlet_and_outlet_can_move_to_other_threads() {
    let (outlet, inlet) = connect("RtThreads", 1, ChannelFormat::Int32);
    let receiver = std::thread::spawn(move || -> Vec<i32> {
        (0..100).map(|_| inlet.pull_sample(TIMEOUT).unwrap().0[0]).collect()
    });
    let sender = std::thread::spawn(move || {
        for k in 0..100 {
            outlet.push_sample(&vec![k]).unwrap();
        }
        outlet // keep the stream alive until everything was received
    });
    assert_eq!(receiver.join().unwrap(), (0..100).collect::<Vec<i32>>());
    drop(sender.join().unwrap());
}
