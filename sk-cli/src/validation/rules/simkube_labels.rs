use json_patch_ext::PointerBuf;
use sk_core::prelude::*;

use crate::validation::expand_pod_spec_template;
use crate::validation::validator::{
    Diagnostic,
    Validator,
    ValidatorType,
};

const HELP: &str = r#"Indicates that some "simkube.io/..." labels or annotations
are present in the trace file; you likely took this trace from a simulated cluster.
It probably will work fine anyways but you may wish to clean these up before running."#;

const SKEL_SUGGESTION: &str = r#"
# WARNING, some of this syntax is currently unsupported by SKEL, but will be soon!
remove(metadata.labels."simkube.io/...");
remove(metadata.annotations."simkube.io/...");
remove(@pst.labels."simkube.io/...");
remove(@pst.annotations."simkube.io/...");
remove(@pst.nodeSelector."simkube.io/...");
remove($x := @pst.tolerations[*] | $x.key == "simkube.io/...", $x);
"#;

const PST_OBJECT_PATHS: &[&str] = &[
    "@pst/metadata/annotations",
    "@pst/metadata/labels",
    "@pst/spec/nodeSelector",
    "@pst/spec/tolerations/*/key",
];

#[derive(Default)]
pub struct SimkubeLabels {}

impl Diagnostic for SimkubeLabels {
    fn check_next_event(&mut self, event: &TraceEvent, config: &TracerConfig) -> anyhow::Result<Vec<usize>> {
        let mut indices = Vec::new();
        for (i, obj) in event.applied_objs.iter().enumerate() {
            let gvk = GVK::from_dynamic_obj(obj)?;
            let matches = obj.labels().keys().any(|k| k.starts_with("simkube.io"))
                || obj.annotations().keys().any(|k| k.starts_with("simkube.io"))
                || PST_OBJECT_PATHS
                    .iter()
                    .flat_map(|p| expand_pod_spec_template(p, &gvk, config))
                    .map(|p| PointerBuf::parse(p).unwrap())
                    .any(|p| {
                        json_patch_ext::matches(&p, &obj.data).iter().any(|(_, v)| {
                            v.as_object()
                                .expect("{p} should be an object")
                                .keys()
                                .any(|k| k.starts_with("simkube.io"))
                        })
                    });
            if matches {
                indices.push(i);
            }
        }

        Ok(indices)
    }
}

pub fn validator() -> Validator {
    Validator {
        type_: ValidatorType::Warning,
        name: "simkube_labels",
        help: HELP,
        skel_suggestion: SKEL_SUGGESTION,
        diagnostic: Box::new(SimkubeLabels::default()),
    }
}
