use purrgress::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PurrStep)]
pub enum MyStage {
    Idle,
    Walk,
    Run,
    IWRChain
}

fn main() {
    let mut purr_train = PurrTrain::with_cursor();
    let mut purr_design = PurrDesign::new();
    let mut purr_route = PurrRoute::new();
    let mut purr_siding = PurrSiding::new();

    design_single(&mut purr_design);
    purr_design.chain(MyStage::IWRChain, PurrRuleLite::instant(), vec![MyStage::Idle, MyStage::Walk, MyStage::Run]);
    purr_route.construct_schedule(&purr_design, SaveMode::Keep, DuplicatePolicy::Overwrite).unwrap();

    purr_siding.launch(MyStage::IWRChain, SaveMode::Clear, &purr_route).unwrap();
    purr_siding.change_rule(MyStage::Run, PurrRuleLite::timer(2.0), ChangeRuleCount::First);

    println!("{purr_train:?}");

    loop {
        rule_update(&mut purr_train);

        let purr_event = purr_train.advance_train();

        if let PurrTrainEvent::Transition { .. } = purr_event { println!("{purr_event:?}"); };

        if purr_event == PurrTrainEvent::Idle {
            purr_siding.launch(MyStage::IWRChain, SaveMode::Clear, &purr_route).unwrap();
            purr_train.attach(&mut purr_siding).unwrap();
            purr_train.clear_line();
        };

        purr_train.shrink_line(10000);
    };
}

fn rule_update<S>(purr_train: &mut PurrTrain<S>) where S: PurrTrack<Rule = PurrRuleLite> {
    let delta = 0.00000006;

    if let Some(route_box) = purr_train.get_current_mut() {
        match &mut route_box.rule {
            PurrRuleLite::Timer(timer) => timer.tick(delta),
            PurrRuleLite::Flag(flag) => flag.set(true),
            _ => {}
        };
    };
}

fn design_single(purr_design: &mut PurrDesign<MyStage, PurrRuleLite>) {
    purr_design.single(MyStage::Idle, PurrRuleLite::timer(2.0));
    purr_design.single(MyStage::Walk, PurrRuleLite::timer(1.0));
    purr_design.single(MyStage::Run, PurrRuleLite::timer(1.0));
}

