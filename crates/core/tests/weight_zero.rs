//! A weight of 0 (pflow-xyz docs/net-schema.md, decision 1): in a one-color
//! net it is an unset weight and reads as 1, on every kind of arc and in every
//! engine; in a colored net a 0 component means the color is not involved.
//!
//! Each command is asked about the net as written and about the same net with
//! the 1 written out. The answers must be the same.

use pflow_native_core::doc::Document;
use pflow_native_core::Session;
use serde_json::{json, Value};

fn arc(source: &str, target: &str, weight: Value, inhibit: bool) -> Value {
    json!({"@type": "Arrow", "source": source, "target": target, "weight": weight,
           "inhibitTransition": inhibit})
}

/// p -> go -> q -> leak -> done, three tokens in p; `extra` adds a place r
/// holding `r` tokens and an arc of `go` on it.
fn doc(flow: Value, extra: Option<(Value, i64)>) -> Value {
    let mut places = json!({
        "p": {"@type": "Place", "initial": [3], "x": 0, "y": 0},
        "q": {"@type": "Place", "initial": [0], "x": 100, "y": 0},
        "done": {"@type": "Place", "initial": [0], "x": 200, "y": 0},
    });
    let mut arcs = vec![
        arc("p", "go", flow.clone(), false),
        arc("go", "q", flow, false),
        arc("q", "leak", json!([1]), false),
        arc("leak", "done", json!([1]), false),
    ];
    if let Some((a, r)) = extra {
        places["r"] = json!({"@type": "Place", "initial": [r], "x": 0, "y": 100});
        arcs.push(a);
    }
    json!({
        "@context": "https://pflow.xyz/schema", "@type": "PetriNet", "@version": "1.1",
        "token": ["https://pflow.xyz/tokens/black"],
        "places": places,
        "transitions": {
            "go": {"@type": "Transition", "rate": 1, "x": 50, "y": 0},
            "leak": {"@type": "Transition", "rate": 1, "x": 150, "y": 0},
        },
        "arcs": arcs,
    })
}

fn session(d: &Value) -> Session {
    let mut s = Session::default();
    s.execute("file.load_json", json!({ "json": d })).unwrap();
    s
}

/// The answer with every artifact it names, or the refusal.
fn ask(d: &Value, id: &str, args: &Value) -> Result<String, String> {
    let mut s = session(d);
    let r = s.execute(id, args.clone()).map_err(|e| e.to_string())?;
    let mut ids = vec![];
    fn walk(v: &Value, ids: &mut Vec<String>) {
        match v {
            Value::String(t) if t.starts_with('a') && t[1..].parse::<u32>().is_ok() => {
                ids.push(t.clone())
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, ids)),
            Value::Object(o) => o.values().for_each(|x| walk(x, ids)),
            _ => {}
        }
    }
    walk(&r, &mut ids);
    let mut out = r.to_string();
    for id in ids {
        out += &s
            .execute("artifact.get", json!({ "id": id }))
            .unwrap()
            .to_string();
    }
    Ok(out)
}

/// Every engine-backed command, small enough to run twice per net.
fn questions() -> Vec<(&'static str, Value)> {
    let heat = json!({"param_x": "go", "param_y": "leak", "x_from": 1, "x_to": 2,
                      "y_from": 1, "y_to": 2, "observable": "q", "steps": 2});
    let two = json!([{"name": "a", "hours": 2, "realizations": 2},
                     {"name": "b", "hours": 2, "realizations": 2, "marking": {"p": 5}}]);
    let game = json!({"sides": {"go": 1, "leak": 1}, "reward": {"q": 1}});
    vec![
        ("sim.enabled", json!({})),
        ("sim.run", json!({"steps": 5, "seed": 1})),
        ("sim.ssa", json!({"t_end": 2, "runs": 2, "seed": 1})),
        ("sim.sde", json!({"t_end": 2, "runs": 2, "seed": 1})),
        ("sim.ode", json!({"t_end": 2})),
        ("sim.equilibrium", json!({"t_max": 50})),
        (
            "sim.scenario",
            json!({"scenario": {"hours": 2, "realizations": 2, "seed": 1}}),
        ),
        ("sim.compare", json!({"seed": 1, "scenarios": two})),
        ("sim.crosscheck", json!({"t_end": 2})),
        (
            "sim.evaluate",
            json!({"objective": "q", "rollouts": 3, "horizon": 2}),
        ),
        (
            "opt.optimize",
            json!({"parameters": [{"transition": "go", "min": 1, "max": 2}],
                   "objectives": [{"place": "q", "sense": "max"}], "samples": 3, "t_end": 1}),
        ),
        ("opt.heatmap", heat),
        ("game.value", game.clone()),
        ("game.move", game),
        ("data.generate", json!({"cases": 3, "seed": 1})),
        ("analysis.diagnose", json!({"observable": "q", "t_end": 2})),
        ("analysis.reachability", json!({})),
        ("analysis.reach", json!({"to": {"done": 3}})),
        ("analysis.incidence", json!({})),
        ("analysis.invariants", json!({})),
        ("analysis.siphons", json!({})),
        ("analysis.validate", json!({})),
        (
            "analysis.verify",
            json!({"properties": [{"kind": "bounded"},
                                  {"kind": "invariant", "expr": "p + q + done == 3"}]}),
        ),
    ]
}

#[test]
fn a_lone_zero_reads_as_one_in_every_command() {
    let zero = json!([0]);
    let one = json!([1]);
    let plain = |w: &Value| doc(w.clone(), None);
    let read = |w: &Value, r| doc(w.clone(), Some((arc("go", "r", w.clone(), true), r)));
    let inhibitor = |w: &Value, r| doc(w.clone(), Some((arc("r", "go", w.clone(), true), r)));
    for (name, z, o) in [
        ("flow", plain(&zero), plain(&one)),
        ("a bare 0", plain(&json!(0)), plain(&one)),
        ("read arc, held", read(&zero, 1), read(&one, 1)),
        ("read arc, empty", read(&zero, 0), read(&one, 0)),
        ("inhibitor, clear", inhibitor(&zero, 0), inhibitor(&one, 0)),
        ("inhibitor, shut", inhibitor(&zero, 1), inhibitor(&one, 1)),
    ] {
        for (id, args) in questions() {
            assert_eq!(ask(&z, id, &args), ask(&o, id, &args), "{name}: {id}");
        }
    }
    // ... and on the plain net every one of them answers.
    for (id, args) in questions() {
        if let Err(e) = ask(&plain(&zero), id, &args) {
            panic!("{id}: {e}");
        }
    }
}

#[test]
fn the_token_game_moves_one_token_over_a_lone_zero() {
    let mut s = session(&doc(json!([0]), None));
    s.execute("sim.fire", json!({"id": "go"})).unwrap();
    assert_eq!(s.marking["p"], vec![2]);
    assert_eq!(s.marking["q"], vec![1]);
    let shut = doc(json!([0]), Some((arc("r", "go", json!([0]), true), 1)));
    assert_eq!(ask(&shut, "sim.enabled", &json!({})).unwrap(), "[]");
}

/// The gallery's net as stored under its old CID, with a lone 0 from
/// `produced` (empty) to `produce`: nothing can fire, as in the editor.
#[test]
fn the_stored_producer_consumer_with_a_lone_zero_is_stuck() {
    let old = include_str!("fixtures/cid/gallery-producer-consumer.json");
    let old: Value = serde_json::from_str(old).unwrap();
    assert!(old["arcs"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["weight"] == json!([0])));
    assert_eq!(ask(&old, "sim.enabled", &json!({})).unwrap(), "[]");
    let mut s = session(&old);
    let r = s.execute("analysis.reachability", json!({})).unwrap();
    assert_eq!(r["states"], 1);
}

#[test]
fn in_a_colored_net_a_zero_component_involves_no_color() {
    let net = |weight: Value| {
        json!({
            "@context": "https://pflow.xyz/schema", "@type": "PetriNet", "@version": "1.1",
            "token": ["https://pflow.xyz/tokens/red", "https://pflow.xyz/tokens/blue"],
            "places": {
                "p": {"@type": "Place", "initial": [0, 2], "x": 0, "y": 0},
                "q": {"@type": "Place", "initial": [0, 0], "x": 100, "y": 0},
            },
            "transitions": {"go": {"@type": "Transition", "x": 50, "y": 0}},
            "arcs": [arc("p", "go", weight, false), arc("go", "q", json!([0, 1]), false)],
        })
    };
    for (weight, left) in [
        (json!([0, 1]), vec![0, 1]),
        (json!([0, 0]), vec![0, 2]),
        (json!([0]), vec![0, 2]),
    ] {
        let mut s = session(&net(weight.clone()));
        s.execute("sim.fire", json!({"id": "go"})).unwrap();
        assert_eq!(s.marking["p"], left, "{weight}");
        assert_eq!(s.marking["q"], vec![0, 1], "{weight}");
    }
}

/// Reading 0 as 1 is not rewriting it: the net keeps its bytes and its CID,
/// and the drawing shows no "0" beside the arc.
#[test]
fn the_zero_stays_as_written() {
    let d = doc(json!([0]), None);
    let s = session(&d);
    assert_eq!(s.doc.to_value()["arcs"][0]["weight"], json!([0]));
    let parsed = Document::from_json(d.to_string().as_bytes()).unwrap();
    assert_eq!(parsed.arcs[0].weight_sum(), 1.0);
    let svg = ask(&d, "export.svg", &json!({})).unwrap();
    let one = ask(&doc(json!([1]), None), "export.svg", &json!({})).unwrap();
    assert_eq!(svg, one);
}
