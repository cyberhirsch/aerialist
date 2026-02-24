use iced::widget::scrollable;

fn test() {
    let id = scrollable::Id::unique();
    let offset = iced::widget::scrollable::AbsoluteOffset { x: 10.0, y: 10.0 };
    let _cmd = scrollable::scroll_to(id.clone(), offset);
}
