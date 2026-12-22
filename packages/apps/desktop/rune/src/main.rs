use colors_vision::state::State;
use colors_vision::{theme, view};
use rune::{App, AppSpec, Cx, El};

fn poll(s: &mut State, _t: f64, tx: &mut rune::Tx) -> bool {
    s.poll(tx)
}

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let kit = theme::linear_kit(dark);
    view::view(s, &kit)
}

fn main() {
    let spec = AppSpec {
        poll: Some(poll),
        // Two-column layout needs ~700pt; below that the readouts clip.
        min_size: Some((720.0, 480.0)),
        ..AppSpec::without_init(
            "Colors Vision — camera colour meter",
            (1100.0, 700.0),
            view_fn,
        )
    };
    App::new(spec).init(State::new).run();
}
