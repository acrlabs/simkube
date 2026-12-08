use sk_testutils::exported_trace_from_json;
fn main() {
    let mut trace = exported_trace_from_json("large_trace");
    let original = trace.events.clone();
    for _ in 0..1000 {
        trace.events.extend(original.clone());
    }
    std::fs::write("largetrace.sktrace", trace.to_bytes().unwrap()).unwrap();
}
