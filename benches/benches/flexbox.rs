//! This file includes benchmarks for very large, pseudo-randomly generated trees
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rand::{Rng, RngExt};
use takia::prelude::*;
use takia::style::{Dimension, Style as TakiaStyle};
#[cfg(feature = "cephal")]
use takia_benchmarks::cephal_helpers::CephalTreeBuilder;
#[cfg(feature = "takia03")]
use takia_benchmarks::takia_03_helpers::Takia03TreeBuilder;
#[cfg(feature = "yoga")]
use takia_benchmarks::yoga_helpers::YogaTreeBuilder;
use takia_benchmarks::{
    BuildTree, BuildTreeExt, FixedStyleGenerator, GenStyle, TakiaTreeBuilder, bench_layout,
    benchmark_group,
};

fn random_dimension(rng: &mut impl Rng) -> Dimension {
    match rng.random_range(0.0..=1.0) {
        rand if rand < 0.2 => auto(),
        rand if rand < 0.8 => length(rng.random_range(0.0..500.0)),
        _ => percent(rng.random_range(0.0..1.0)),
    }
}

#[derive(Clone)]
pub struct RandomStyleGenerator;
impl GenStyle<TakiaStyle> for RandomStyleGenerator {
    fn create_leaf_style(&mut self, rng: &mut impl Rng) -> TakiaStyle {
        TakiaStyle {
            size: Size {
                width: random_dimension(rng),
                height: random_dimension(rng),
            },
            ..Default::default()
        }
    }
    fn create_container_style(&mut self, rng: &mut impl Rng) -> TakiaStyle {
        TakiaStyle {
            size: Size {
                width: random_dimension(rng),
                height: random_dimension(rng),
            },
            ..Default::default()
        }
    }
}

fn random_inset(rng: &mut impl Rng) -> LengthPercentageAuto {
    match rng.random_range(0.0..=1.0) {
        rand if rand < 0.4 => auto(),
        rand if rand < 0.8 => length(rng.random_range(0.0..500.0)),
        _ => percent(rng.random_range(0.0..1.0)),
    }
}

/// Generates absolutely positioned leaf nodes (with random insets) inside relatively positioned
/// containers, so that the out-of-flow positioning pass does the bulk of the work.
#[derive(Clone)]
pub struct RandomAbsoluteStyleGenerator;
impl GenStyle<TakiaStyle> for RandomAbsoluteStyleGenerator {
    fn create_leaf_style(&mut self, rng: &mut impl Rng) -> TakiaStyle {
        TakiaStyle {
            position: Position::Absolute,
            inset: Rect {
                left: random_inset(rng),
                right: random_inset(rng),
                top: random_inset(rng),
                bottom: random_inset(rng),
            },
            size: Size {
                width: random_dimension(rng),
                height: random_dimension(rng),
            },
            ..Default::default()
        }
    }
    fn create_container_style(&mut self, rng: &mut impl Rng) -> TakiaStyle {
        TakiaStyle {
            position: Position::Relative,
            size: Size {
                width: random_dimension(rng),
                height: random_dimension(rng),
            },
            ..Default::default()
        }
    }
}

macro_rules! run_benchmark {
    (
        $TreeBuilder:ty,
        $tree_builder_name:literal,
        $benchmark_name:expr,
        $group:ident,
        $builder:ident,
        $params:expr,
        $generate_style:expr,
        $generate_tree:expr
    ) => {
        let benchmark_id = BenchmarkId::new(
            format!("{} {}", $tree_builder_name, $benchmark_name),
            $params,
        );
        let mut tree = None;
        $group.bench_with_input(benchmark_id, $params, |b, _params| {
            bench_layout(
                b,
                &mut tree,
                || -> $TreeBuilder {
                    let mut $builder = <$TreeBuilder>::new($generate_style());
                    $generate_tree;
                    $builder
                },
                |builder| builder.mark_all_dirty(),
                |builder| builder.compute_layout(None, None),
            )
        });
    };
}

macro_rules! benchmark_each_library {
    ($benchmark_name: expr, $group: ident, $builder: ident, $params: expr, $generate_style: expr, $generate_tree: expr) => {
        #[cfg(feature = "cephal")]
        run_benchmark!(CephalTreeBuilder<_, _>, "cephal", $benchmark_name, $group, $builder, $params, $generate_style, $generate_tree);
        #[cfg(feature = "yoga")]
        run_benchmark!(YogaTreeBuilder<_, _>, "Yoga", $benchmark_name, $group, $builder, $params, $generate_style, $generate_tree);
        #[cfg(feature = "takia03")]
        run_benchmark!(Takia03TreeBuilder<_, _>, "Takia 0.3", $benchmark_name, $group, $builder, $params, $generate_style, $generate_tree);

        run_benchmark!(TakiaTreeBuilder<_, _>, "Takia main", $benchmark_name, $group, $builder, $params, $generate_style, $generate_tree);
    };
}

fn huge_nested_benchmarks(c: &mut Criterion) {
    let node_counts = [
        #[cfg(feature = "small")]
        1_000u32,
        10_000,
        #[cfg(feature = "large")]
        100_000,
    ];

    let mut group = benchmark_group(c, "yoga 'huge nested'");
    let style = Style {
        size: length(10.0),
        flex_grow: 1.0,
        ..Default::default()
    };
    for node_count in node_counts.iter() {
        benchmark_each_library!(
            "",
            group,
            builder,
            node_count,
            || FixedStyleGenerator(style.clone()),
            builder.build_deep_hierarchy(*node_count, 10)
        );
    }
    group.finish();
}

fn wide_benchmarks(c: &mut Criterion) {
    let node_counts = [
        #[cfg(feature = "small")]
        1_000u32,
        10_000,
        #[cfg(feature = "large")]
        100_000,
    ];

    let mut group = benchmark_group(c, "Wide tree");
    for node_count in node_counts.iter() {
        benchmark_each_library!(
            "(2-level hierarchy)",
            group,
            builder,
            node_count,
            || RandomStyleGenerator,
            builder.build_flat_hierarchy(*node_count)
        );
    }
    group.finish();
}

fn absolute_benchmarks(c: &mut Criterion) {
    let node_counts = [
        #[cfg(feature = "small")]
        1_000u32,
        10_000,
        #[cfg(feature = "large")]
        100_000,
    ];

    let mut group = benchmark_group(c, "Absolutely positioned leaves");
    for node_count in node_counts.iter() {
        benchmark_each_library!(
            "(2-level hierarchy)",
            group,
            builder,
            node_count,
            || RandomAbsoluteStyleGenerator,
            builder.build_flat_hierarchy(*node_count)
        );
    }
    group.finish();
}

fn deep_random_benchmarks(c: &mut Criterion) {
    let mut group = benchmark_group(c, "Deep tree (random size)");
    let benches = [
        (4000, "(12-level hierarchy)"),
        (10_000, "(14-level hierarchy)"),
        #[cfg(feature = "large")]
        (100_000, "(17-level hierarchy)"),
    ];
    for (node_count, label) in benches.iter() {
        benchmark_each_library!(
            label,
            group,
            builder,
            node_count,
            || RandomStyleGenerator,
            builder.build_deep_hierarchy(*node_count, 2)
        );
    }
    group.finish();
}

fn deep_auto_benchmarks(c: &mut Criterion) {
    let benches = [
        (4000, "(12-level hierarchy)"),
        (10_000, "(14-level hierarchy)"),
        #[cfg(feature = "large")]
        (100_000, "(17-level hierarchy)"),
    ];
    let style = Style {
        flex_grow: 1.0,
        margin: length(10.0),
        ..Default::default()
    };

    let mut group = benchmark_group(c, "Deep tree (auto size)");
    for (node_count, label) in benches.iter() {
        benchmark_each_library!(
            label,
            group,
            builder,
            node_count,
            || FixedStyleGenerator(style.clone()),
            builder.build_deep_hierarchy(*node_count, 2)
        );
    }
    group.finish();
}

fn super_deep_benchmarks(c: &mut Criterion) {
    let benches = [
        #[cfg(feature = "small")]
        50u32,
        100,
        #[cfg(feature = "large")]
        200,
    ];

    #[derive(Clone)]
    struct SuperDeepStyleGen;
    impl GenStyle<TakiaStyle> for SuperDeepStyleGen {
        fn create_leaf_style(&mut self, _rng: &mut impl Rng) -> TakiaStyle {
            // let flex_direction = if rng.gen::<f32>() < 0.5 { FlexDirection::Column } else {
            // FlexDirection::Row };
            let flex_direction = FlexDirection::Row;
            Style {
                flex_direction,
                flex_grow: 1.0,
                margin: length(10.0),
                ..Default::default()
            }
        }
        fn create_container_style(&mut self, rng: &mut impl Rng) -> TakiaStyle {
            self.create_leaf_style(rng)
        }
    }

    let mut group = benchmark_group(c, "super deep");

    for depth in benches.iter() {
        // Yoga is particularly slow at these benchmarks, so we gate them behind a separate feature
        // flag
        #[cfg(all(feature = "yoga", feature = "yoga-super-deep"))]
        run_benchmark!(
            YogaTreeBuilder<_,_>,
            "Yoga",
            "",
            group,
            builder,
            depth,
            || SuperDeepStyleGen,
            builder.build_super_deep_hierarchy(*depth, 3)
        );
        #[cfg(feature = "takia03")]
        run_benchmark!(
            Takia03TreeBuilder<_,_>,
            "Takia 0.3",
            "",
            group,
            builder,
            depth,
            || SuperDeepStyleGen,
            builder.build_super_deep_hierarchy(*depth, 3)
        );
        #[cfg(feature = "cephal")]
        run_benchmark!(
            CephalTreeBuilder<_,_>,
            "cephal",
            "",
            group,
            builder,
            depth,
            || SuperDeepStyleGen,
            builder.build_super_deep_hierarchy(*depth, 3)
        );

        run_benchmark!(
            TakiaTreeBuilder<_,_>,
            "Takia main",
            "",
            group,
            builder,
            depth,
            || SuperDeepStyleGen,
            builder.build_super_deep_hierarchy(*depth, 3)
        );
    }
    group.finish();
}

fn takia_benchmarks(c: &mut Criterion) {
    huge_nested_benchmarks(c);
    wide_benchmarks(c);
    absolute_benchmarks(c);
    deep_auto_benchmarks(c);
    deep_random_benchmarks(c);
    super_deep_benchmarks(c);
}

criterion_group!(name = benches; config = takia_benchmarks::criterion_config(); targets = takia_benchmarks);
criterion_main!(benches);
