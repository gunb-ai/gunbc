//! The same deterministic operations on each layout in a separate executable.
//! Wall time is an observation, never a correctness threshold.
use super::Sequence;
use std::hint::black_box;
use std::rc::Rc;
use std::time::Instant;

// Vary the actual drop layout, not just the type name. Each record is created
// once, outside timed regions. No operation needs T: Clone.
struct Record<const N: usize> {
    id: usize,
    fields: [String; N],
}

fn record<const N: usize>(id: usize) -> Rc<Record<N>> {
    Rc::new(Record {
        id,
        fields: std::array::from_fn(|_| String::new()),
    })
}

fn check<const N: usize>() {
    let mut tree = Sequence::<Record<N>>::new();
    assert!(tree.get(0).is_none());
    let retained = record(64);
    let weak = Rc::downgrade(&retained);
    {
        for id in 0..8193 {
            tree.push(if id == 64 {
                retained.clone()
            } else {
                record(id)
            });
        }
        // A snapshot must share complete pages. Copying every Rc would
        // preserve element identity while making branching linear.
        let count_before_clone = Rc::strong_count(&retained);
        let original = tree.clone();
        assert_eq!(Rc::strong_count(&retained), count_before_clone);
        let old = tree.replace(64, record(10_000));
        assert!(Rc::ptr_eq(&old, &retained));
        assert!(std::ptr::eq(original.get(64).unwrap(), retained.as_ref()));
        assert_eq!(tree.get(64).unwrap().id, 10_000);
        assert_eq!(tree.get(64).unwrap().fields.len(), N);
        assert!(tree.get(8193).is_none());
        for boundary in [0, 1, 63, 64, 65, 4095, 4096, 4097, 8192, 8193] {
            let mut left = original.clone();
            let right = left.split(boundary);
            assert!(left.iter().map(|r| r.id).eq(0..boundary));
            assert!(right.iter().map(|r| r.id).eq(boundary..8193));
            left.append(right);
            assert!(left.iter().map(|r| r.id).eq(0..8193));
        }
        let mut branch = original.clone();
        branch.append(original.clone());
        assert!(branch
            .iter()
            .map(|r| r.id)
            .eq((0..8193).cycle().take(16386)));
        assert!(original.into_values().map(|r| r.id).eq(0..8193));
    }
    drop(tree);
    assert_eq!(Rc::strong_count(&retained), 1);
    drop(retained);
    assert!(weak.upgrade().is_none());
}

// Splits leave uneven pages. Alternate which side grows so joins must
// descend on both the left and right. Keep old roots live throughout.
fn mixed_versions() {
    let mut tree = Sequence::<Record<3>>::new();
    let mut model = Vec::new();
    let mut history = Vec::new();
    for step in 0..512 {
        for _ in 0..(step * 17 % 39 + 1) {
            let id = model.len();
            tree.push(record(id));
            model.push(id);
        }
        if step % 31 == 0 {
            history.push((tree.clone(), model.clone()));
        }
        let index = step * 7919 % model.len();
        let prior = tree.replace(index, record(100_000 + step));
        assert_eq!(
            prior.id,
            std::mem::replace(&mut model[index], 100_000 + step)
        );
        let cut = (step * 3571) % (model.len() + 1);
        let mut suffix = tree.split(cut);
        if step % 2 == 0 {
            suffix.append(tree);
            tree = suffix;
            model.rotate_left(cut);
        } else {
            tree.append(suffix);
        }
        assert_eq!(tree.get(index).unwrap().id, model[index]);
        assert!(tree.iter().map(|r| r.id).eq(model.iter().copied()));
    }
    for (version, expected) in history {
        assert!(version.into_values().map(|r| r.id).eq(expected));
    }
}

fn median(mut run: impl FnMut()) -> u128 {
    run();
    let mut samples = [0; 9];
    for time in &mut samples {
        let start = Instant::now();
        run();
        *time = start.elapsed().as_nanos();
    }
    samples.sort_unstable();
    samples[4]
}

pub(super) fn exercise() {
    mixed_versions();
    check::<1>();
    check::<2>();
    check::<3>();
    check::<4>();
    check::<5>();
    check::<6>();
    check::<7>();
    check::<8>();
    check::<9>();
    check::<10>();
    check::<11>();
    check::<12>();

    // Include a partial tail so snapshots pay for the growing edge.
    const LEN: usize = 32768 + 31;
    let records: Vec<_> = (0..LEN).map(record::<3>).collect();
    let build = || {
        let mut tree = Sequence::<Record<3>>::new();
        for value in &records {
            tree.push(value.clone());
        }
        tree
    };
    let tree = build();
    // Retain both versions and check that changing one path copies at
    // most the boundary pages. Measuring all counts catches a flat copy.
    let before: Vec<_> = records.iter().map(Rc::strong_count).collect();
    let mut fork = tree.clone();
    fork.replace(LEN / 2, record(LEN));
    let extra_handles: usize = records
        .iter()
        .zip(before)
        .map(|(value, count)| Rc::strong_count(value) - count)
        .sum();
    assert!(extra_handles <= 2 * 64);
    assert_eq!(tree.get(LEN / 2).unwrap().id, LEN / 2);
    assert_eq!(fork.get(LEN / 2).unwrap().id, LEN);
    drop(fork);

    let short = median(|| {
        for group in records.chunks_exact(4) {
            let mut list = Sequence::<Record<3>>::new();
            for value in group {
                list.push(value.clone());
            }
            drop(black_box(list));
        }
    });
    let join = median(|| {
        for i in 0..256 {
            let mut version = tree.clone();
            let suffix = version.split(i * 7919 % LEN);
            version.append(suffix);
            drop(black_box(version));
        }
    });
    let build_drop = median(|| drop(black_box(build())));
    let read = median(|| {
        let sum: usize = (0..LEN).map(|i| tree.get(i * 7919 % LEN).unwrap().id).sum();
        assert_eq!(black_box(sum), LEN * (LEN - 1) / 2);
    });
    let scan = median(|| {
        let sum: usize = tree.iter().map(|r| r.id).sum();
        assert_eq!(black_box(sum), LEN * (LEN - 1) / 2);
    });
    let branch = median(|| {
        for (i, item) in records.iter().take(1024).enumerate() {
            let mut branch = tree.clone();
            black_box(branch.replace(i * 7919 % LEN, item.clone()));
            black_box(branch);
        }
    });
    println!("layout={} slot_bytes={} fork_extra_handles={extra_handles} short_ns={short} split_join_ns={join} build_drop_ns={build_drop} read_ns={read} scan_ns={scan} branch_ns={branch}",
        module_path!(), Sequence::<Record<3>>::slot_bytes());
}
