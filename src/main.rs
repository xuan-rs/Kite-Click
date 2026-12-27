use sagui::prelude::*;

fn counter() -> impl View {
    let count = signal(0);
    col![
        text(move || format!("Count: {}", count.get())).heading(),
        row![
            button("Increment").primary().on_click(move || count.update(|n| *n += 1)),
            button("Reset").on_click(move || count.set(0)),
        ].gap(8),
    ].gap(12).padding(20)
}

fn main() {
    App::new().title("Counter").size(360, 160).run(counter);
}
