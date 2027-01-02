//! A cursor can walk a list while a plain read sees the remaining suffix (#15077).
//! A read inside a lambda, an escaping tail, or a tail passed to another parameter
//! must keep the skip realization. Run both shapes, including odd-length inputs.

//! Run with cargo test -p v1-compiler --test tco_cursor_list_walk. Required CI does not execute
//! Rust integration tests (gunbc.rung_drop v2_native_route_off_the_merge_path); the required
//! `witnesses` steps emit, build and start two binaries and run no test, so this is on-demand
//! evidence, not merge-path coverage. The decision it pins is the seed emitter's
//! `v1.compiler.emit_rust` `tco_cursor_plan`.

mod emitted;

use std::rc::Rc;

const SOURCE: &str = r#"module cursor_probe

import std.algebra { Cons, Empty, FreeMonoid }

fn walk_pos(xs: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: h, tail: t } => walk_pos(t, acc + h)
  }
}

fn walk_escape(xs: FreeMonoid<Int>, acc: Int) -> FreeMonoid<Int> {
  match xs {
    Empty => Empty
    Cons { head: h, tail: t } => if h == 0 { t } else { walk_escape(t, acc + h) }
  }
}

fn walk_xs_after(xs: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: h, tail: t } => walk_xs_after(t, acc + h + (xs |> count))
  }
}

fn call(f: fn() -> Int) -> Int { f() }

fn walk_captured(xs: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: h, tail: t } => walk_captured(t, acc + h + call(fn() { xs |> count }))
  }
}

fn walk_other_pos(xs: FreeMonoid<Int>, ys: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: h, tail: t } => walk_other_pos(ys, t, acc + h)
  }
}

fn dot_lockstep(xs: FreeMonoid<Int>, ys: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: a, tail: xt } =>
      match ys {
        Empty => acc
        Cons { head: b, tail: yt } => dot_lockstep(xt, yt, acc + a * b)
      }
  }
}

fn dot_reset(xs: FreeMonoid<Int>, ys: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: a, tail: xt } =>
      match ys {
        Empty => dot_reset(acc: acc + a, ys: Empty, xs: xt)
        Cons { head: b, tail: yt } => dot_reset(xt, yt, acc + a * b)
      }
  }
}

fn range_from(start: Int, n: Int) -> FreeMonoid<Int> {
  if n == 0 { Empty } else { Cons { head: start, tail: range_from(n: n - 1, start: start + 1) } }
}

fn rotate(a: Int, b: Int, __tco_0: Int, n: Int) -> Int {
  if n == 0 { a } else { rotate(b: __tco_0, __tco_0: a, a: b, n: n - 1) }
}

fn walk_depth2(xs: FreeMonoid<Int>, acc: Int) -> Int {
  match xs {
    Empty => acc
    Cons { head: a, tail: Cons { head: b, tail: r } } => walk_depth2(r, acc + a + b)
    Cons { head: a, tail: Empty } => acc + a
  }
}
"#;

fn fn_text<'a>(emitted: &'a str, name: &str) -> &'a str {
    let at = emitted
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("no fn {name} in emitted module"));
    let rest = &emitted[at..];
    let end = ["\nfn ", "\npub fn "]
        .iter()
        .filter_map(|prefix| rest.find(prefix))
        .min()
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn cursor_is_taken_exactly_where_the_tail_is_unobservable() {
    let root = v1_compiler::cli_run::workspace_root();
    let sources = v1_compiler::cli_run::resolve_virtual_entry_compile_closure(
        "cursor_probe.dag",
        SOURCE,
        &[
            root.join("dag").display().to_string(),
            root.join("src/v2").display().to_string(),
        ],
    )
    .expect("resolve the cursor fixture and its reference providers");
    emitted::run(
        "cursor_probe",
        Rc::new(sources.into()),
        |emitted| {
            for (name, cursor) in [
                ("walk_pos", true),
                ("walk_depth2", true),
                ("dot_lockstep", true),
                ("dot_reset", true),
                ("walk_escape", false),
                ("walk_xs_after", true),
                ("walk_captured", false),
                ("walk_other_pos", false),
            ] {
                let text = fn_text(emitted, name);
                assert_eq!(
                    text.contains("__tco_cursor"),
                    cursor,
                    "{name}: cursor realization expected={cursor}\n{text}"
                );
                if !cursor {
                    assert!(
                        text.contains("skip("),
                        "{name} must keep the skip realization\n{text}"
                    );
                }
            }

            let after = fn_text(emitted, "walk_xs_after");
            assert!(
                after.contains("skip(__tco_cursor_xs)"),
                "a read of xs must see the remaining suffix\n{after}"
            );

            // Two lists walked in lockstep: each is a cursor, named by its own param, and neither pays `skip`.
            for name in ["dot_lockstep", "dot_reset"] {
                let text = fn_text(emitted, name);
                for cursor in ["__tco_cursor_xs", "__tco_cursor_ys"] {
                    assert!(text.contains(cursor), "{name}: expected {cursor}\n{text}");
                }
                assert!(
                    !text.contains("skip("),
                    "{name}: a cursor walk must not skip\n{text}"
                );
            }
        },
        r#"pub use v1_compiler::*;
mod cursor_probe;
fn main() {
    use cursor_probe::*;
    use std::rc::Rc;
    for n in 0..9i64 {
        let xs: im::Vector<i64> = (1..=n).collect();
        let want: i64 = xs.iter().sum();
        assert_eq!(walk_pos(Rc::new(xs.clone()), 0), want, "walk_pos n={n}");
        assert_eq!(rotate(3, 5, 11, n), [3, 5, 11][n as usize % 3], "rotate n={n}");
        assert_eq!(walk_captured(Rc::new(xs.clone()), 0), want + n * (n + 1) / 2, "walk_captured n={n}");
        assert_eq!(walk_depth2(Rc::new(xs.clone()), 0), want, "walk_depth2 n={n}");
        assert_eq!(walk_xs_after(Rc::new(xs.clone()), 0), want + n * (n + 1) / 2, "walk_xs_after n={n}");
        let zs: im::Vector<i64> = (1..=n).collect();
        let squares: i64 = xs.iter().map(|x| x * x).sum();
        assert_eq!(dot_lockstep(Rc::new(xs.clone()), Rc::new(zs.clone()), 0), squares, "dot_lockstep n={n}");
        assert_eq!(dot_reset(Rc::new(xs.clone()), Rc::new(zs.clone()), 0), squares, "dot_reset n={n}");
        let short: im::Vector<i64> = (1..=n / 2).collect();
        let short_dot: i64 = (1..=n / 2).map(|x| x * x).sum::<i64>() + (n / 2 + 1..=n).sum::<i64>();
        assert_eq!(dot_reset(Rc::new(xs.clone()), Rc::new(short.clone()), 0), short_dot, "dot_reset short n={n}");
        assert_eq!(dot_lockstep(Rc::new(xs.clone()), Rc::new(short.clone()), 0), (1..=n / 2).map(|x| x * x).sum::<i64>(), "dot_lockstep short n={n}");
        let ys: im::Vector<i64> = im::Vector::new();
        let other = walk_other_pos(Rc::new(xs.clone()), Rc::new(ys), 0);
        assert!(other >= 0);
    }
    assert_eq!(*range_from(-1, 2), im::vector![-1, 0]);
    let with_zero: im::Vector<i64> = im::vector![3, 0, 5, 6];
    assert_eq!(*walk_escape(Rc::new(with_zero), 0), im::vector![5, 6]);
}
"#,
    );
}
