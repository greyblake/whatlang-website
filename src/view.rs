use crate::{Model, Msg};
use seed::{prelude::*, *};

mod code;
mod drum;
mod receiver;
mod scoring;

pub fn view(model: &Model) -> Vec<Node<Msg>> {
    vec![
        receiver::view(model),
        code::view(&model.detection),
        scoring::view(&model.detection, model.show_all_candidates),
    ]
}

fn heading(title: &str, text: Vec<Node<Msg>>) -> Node<Msg> {
    div![
        C!["max-w-2xl"],
        h2![C!["text-3xl tracking-tight text-ink"], title],
        p![C!["mt-3 text-base leading-relaxed text-soft"], text],
    ]
}
