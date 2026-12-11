use std::hint::black_box;
use std::time::Duration;

// some nice tests to write
// e2e trace without cli scaffolding
// e2e trace without counting import time
// e2e trace without counting serialization overhead
// selector test through delete command
use criterion::{
    BenchmarkId,
    Criterion,
    criterion_group,
    criterion_main,
};
use kube::api::DynamicObject;
use serde_json::Value;
use sk_core::prelude::TraceEvent;
use sk_core::trace::Trace;
use sk_skel::{
    apply_skel,
    parse_skel_commands,
    process_event,
};
use sk_testutils::exported_trace_from_json;
const EXAMPLE_SKEL_PATH: &str = "../examples/sanitize.skel";
const DSB_TRACE_PATH: &str = "../examples/traces/dsb-scaling.sktrace";

fn trace_import(c: &mut Criterion) {
    let data = std::fs::read(DSB_TRACE_PATH).unwrap();
    c.bench_function("Import to trace", |f| {
        f.iter_batched(
            || data.clone(),
            |data| Trace::import(black_box(data), black_box(None)),
            criterion::BatchSize::SmallInput,
        ) // our current dsb file is not very large
    });
}
fn skel_parse(c: &mut Criterion) {
    let data = std::fs::read_to_string(EXAMPLE_SKEL_PATH).unwrap();
    let data = data.as_str();
    c.bench_function("parse", |f| {
        f.iter(|| parse_skel_commands(black_box(data), black_box(1234))) // our current dsb file is not very large
    });
}
fn skel_e2e(c: &mut Criterion) {
    let skel_str = std::fs::read_to_string(EXAMPLE_SKEL_PATH).unwrap();
    let skel_str = skel_str.as_str();
    let trace = exported_trace_from_json("large_trace");
    c.bench_function("e2e", |f| f.iter(|| apply_skel(black_box(&trace), black_box(skel_str), Default::default())));
    c.bench_function("e2e-nocounter", |f| f.iter(|| apply_skel(black_box(&trace), black_box(skel_str), None)));
}
fn validation_object_with_n_containers(n: usize) -> DynamicObject {
    let trace = exported_trace_from_json("validation_trace");
    let mut base_obj = trace.events[0].applied_objs[0].clone();
    let container = base_obj.data["spec"]["template"]["spec"]["containers"][0].clone();
    let containers: Vec<_> = (0..n)
        .map(|i| {
            let mut c = container.clone();
            c["name"] = Value::String(format!("container-{}", i));
            c
        })
        .collect();
    base_obj.data["spec"]["template"]["spec"]["containers"] = Value::Array(containers);
    base_obj
}

fn validation_object_with_n_initcontainers(n: usize) -> DynamicObject {
    let trace = exported_trace_from_json("validation_trace");
    let mut base_obj = trace.events[0].applied_objs[0].clone();
    let container = base_obj.data["spec"]["template"]["spec"]["containers"][0].clone();
    let containers: Vec<_> = (0..n)
        .map(|i| {
            let mut c = container.clone();
            c["name"] = Value::String(format!("container-{}", i));
            c
        })
        .collect();
    base_obj.data["spec"]["template"]["spec"]["containers"] = Value::Null;
    base_obj.data["spec"]["template"]["spec"]["initContainers"] = Value::Array(containers);
    base_obj
}
// this mostly exists to test selectors against each other
fn skel_conatiner_sweep_remove_img(c: &mut Criterion) {
    let ts = 0;
    let with_var =
        parse_skel_commands("remove($x := spec.template.spec.containers[*] | exists($x.env), $x.env);", ts).unwrap();
    let without_var = parse_skel_commands("remove(spec.template.spec.containers[*].env);", ts).unwrap();
    let mut group = c.benchmark_group("container sweep");
    // three samples so we can differentiate linear vs exponential behavior
    for n in [1, 4, 64] {
        let obj = validation_object_with_n_containers(n);
        let deadweight_obg = validation_object_with_n_initcontainers(n);
        let evt = TraceEvent { applied_objs: vec![obj], ..Default::default() };
        let deadweight_evt = TraceEvent {
            applied_objs: vec![deadweight_obg],
            ..Default::default()
        };
        group.throughput(criterion::Throughput::Elements(std::cmp::max(1, n as u64)));
        group.warm_up_time(Duration::from_secs(3));
        group.bench_function(BenchmarkId::new("with-var", n), |f| {
            f.iter(|| process_event(&with_var, black_box(&evt)));
        });
        group.bench_function(BenchmarkId::new("deadweight-with-var", n), |f| {
            f.iter(|| process_event(&with_var, black_box(&deadweight_evt)));
        });
        group.bench_function(BenchmarkId::new("without-var", n), |f| {
            f.iter(|| process_event(&without_var, black_box(&evt)));
        });
        group.bench_function(BenchmarkId::new("deadweight-without-var", n), |f| {
            f.iter(|| process_event(&without_var, black_box(&deadweight_evt)));
        });
        // we want them to do the same work
        assert_eq!(process_event(&without_var, &evt).unwrap(), process_event(&with_var, &evt).unwrap());
    }
}
fn skel_conatiner_sweep_commands(c: &mut Criterion) {
    let ts = 0;
    let mut group = c.benchmark_group("container-sweep-commands");
    group.warm_up_time(Duration::from_secs(3));
    let tests = [
        ("baseline-remove-wo-var", "remove(spec.template.spec.containers[*].env);"),
        (
            "modify-subst-key-value",
            "modify($x := metadata.labels.\"simkube.dev/key\" | exists($x)
            && $y := spec.template.spec.containers[*] | $y.args[0] == \"PLACEHOLDER\",
       $y.args[0] = $x);",
        ),
    ];
    for n in [1, 4, 64] {
        group.throughput(criterion::Throughput::Elements(std::cmp::max(1, n as u64)));
        for (test_name, test_skel_str) in tests {
            let skel = parse_skel_commands(test_skel_str, ts).unwrap();
            let obj = validation_object_with_n_containers(n);
            let evt = TraceEvent { applied_objs: vec![obj], ..Default::default() };
            group.bench_function(BenchmarkId::new(test_name, n), |f| {
                f.iter(|| process_event(&skel, black_box(&evt)));
            });
        }
    }
}


// first entry is group name must match criterion_main!
criterion_group!(
    skel,
    trace_import,
    skel_parse,
    skel_e2e,
    skel_conatiner_sweep_remove_img,
    skel_conatiner_sweep_commands,
);
criterion_main!(skel);
