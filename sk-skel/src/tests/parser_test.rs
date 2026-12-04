use pest::Parser;

use super::*;

#[rstest]
#[case("# foo bar")]
#[case("remove(status);")]
#[case("remove(*, spec.template.spec);")]
#[case("remove(spec.template.spec.nodeSelector.\"simkube.dev/foo\" == \"bar\", metadata.labels);")]
#[case(
    "remove(@t >= 12345
        && @t <= 45677
        && spec.template.spec.nodeSelector.\"simkube.dev/foo\" == \"bar\",
      metadata);"
)]
#[case("remove(!exists(spec.template.tolerations), metadata.labels);")]
#[case("remove(@t == 1 && exists(spec.template.tolerations), metadata.labels);")]
#[case(
    "remove(exists(spec.template.spec.containers[*].env[*].valueFrom.secretKeyRef), metadata.labels.\"simkube.io/dev\");"
)]
#[case("remove($x := spec.template.spec.containers[*].env[*] | exists($x.valueFrom.secretKeyRef), $x);")]
#[case("remove($x := spec.template.spec.containers[*].env[*] | !exists($x.valueFrom.secretKeyRef), $x);")]
#[case(
    "remove(@t >= 10m
        && spec.template.spec.nodeSelector.\"simkube.dev/foo\" == \"bar\"
        && $p := spec.template.spec.tolerations[*] | $p.key <= 1234,
      $p.value);"
)]
#[case(
    "remove($x := spec.template.spec.volumes[*] | exists($x.secret)
        && $y := spec.template.spec.containers[*].volumeMounts[*] | $y.name == $x.name,
      $y);"
)]
#[case(
    "modify(@t >= 10m && spec.template.spec.nodeSelector.\"simkube.dev/foo\" == \"bar\",
      spec.template.spec.nodeSelector.\"simkube.dev/foo\" = \"baz\");"
)]
#[case("delete(@t >= 10m && spec.template.spec.nodeSelector.\"simkube.dev/foo\" == \"bar\");")]
#[case("remove(@pts.nodeSelector);")]
#[case("remove($x := @pts.containers[*] | $x.name == \"foo\", $x);")]
fn test_skel_should_parse(#[case] command: &str) {
    assert_ok!(SkelParser::parse(Rule::skel, command));
}

#[rstest]
#[case("remove(status")]
#[case("remove(* && status == \"foo\", metadata);")]
#[case("remove(@status);")]
#[case("remove(sta%tus);")]
#[case("remove($x := spec.template.spec.volumes[*] | exists($x.secret), spec.template.spec.$x);")]
#[case(
    "remove($x := spec.template.spec.volumes[*] | exists($x.secret)
        && $y := spec.template.spec.containers[*].volumeMounts[*] | $y.name == /foo/bar/baz,
      $y);"
)]
#[case(
    "remove($x := spec.template.spec.volumes[*] | exists($x.secret)
        && $y := spec.template.spec.containers[*].volumeMounts[*] | $y.name == \"asdf\",
      $x.$y);"
)]
#[case("remove(asdf.@pts.nodeSelector);")]
#[case("remove($x := foo.bar | exists($x.@pts), $x;")]
#[case("remove($x := foo.@pts, $x);")]
#[case("remove($x := foo.bar | exists($x), $x.@pts);")]
#[case("remove($x := foo.bar | exists($x), @pts.$x);")]
fn test_skel_should_not_parse(#[case] command: &str) {
    assert_err!(SkelParser::parse(Rule::skel, command));
}
