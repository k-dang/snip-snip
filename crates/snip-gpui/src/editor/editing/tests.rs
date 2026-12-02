use snip_core::{Point, Renderer, RgbaImage};

use super::{Editing, Tool};

fn drag(model: &mut Editing, from: Point, to: Point) {
    model.pointer_down(from, 1., 1., false);
    model.update_gesture(to, false, 1.);
    model.finish_gesture();
}

fn select(model: &mut Editing, position: Point) {
    model.set_tool(Tool::Select);
    model.pointer_down(position, 1., 1., false);
    model.finish_gesture();
}

#[test]
fn a_corner_drag_returning_to_its_start_preserves_redo() {
    let mut model = Editing::new(RgbaImage::new(320, 200));
    model.set_tool(Tool::Rectangle);
    drag(&mut model, Point::new(40., 40.), Point::new(100., 90.));
    let original = model.document().annotations.clone();
    model.set_tool(Tool::Select);
    drag(&mut model, Point::new(70., 40.), Point::new(90., 60.));
    let moved = model.document().annotations.clone();
    model.restore_history(false);
    select(&mut model, Point::new(70., 40.));
    let corner = Point::new(40., 40.);
    model.pointer_down(corner, 1., 1., false);
    model.update_gesture(Point::new(20., 20.), false, 1.);
    model.update_gesture(corner, false, 1.);
    model.finish_gesture();
    assert_eq!(model.document().annotations, original);
    model.restore_history(true);
    assert_eq!(model.document().annotations, moved);
}

#[test]
fn an_unchanged_shift_arrow_resize_preserves_redo() {
    let mut model = Editing::new(RgbaImage::new(320, 200));
    model.set_tool(Tool::Arrow);
    drag(&mut model, Point::new(40., 40.), Point::new(40., 100.));
    model.set_tool(Tool::Rectangle);
    drag(&mut model, Point::new(200., 120.), Point::new(260., 160.));
    let complete = model.document().annotations.clone();
    model.restore_history(false);
    select(&mut model, Point::new(40., 70.));
    let head = Point::new(40., 100.);
    model.pointer_down(head, 1., 1., false);
    model.update_gesture(Point::new(60., 120.), true, 1.);
    model.update_gesture(head, true, 1.);
    model.finish_gesture();
    model.restore_history(true);
    assert_eq!(model.document().annotations, complete);
    model.restore_history(false);
    model.restore_history(false);
    assert!(model.document().annotations.is_empty());
}

#[test]
fn resizing_an_arrow_composites_only_when_it_lifts_and_lands() {
    let mut model = Editing::new(RgbaImage::new(320, 200));
    model.set_tool(Tool::Arrow);
    drag(&mut model, Point::new(40., 40.), Point::new(200., 100.));
    select(&mut model, Point::new(120., 70.));
    model.take_preview();

    model.pointer_down(Point::new(200., 100.), 1., 1., false);
    model.update_gesture(Point::new(220., 110.), false, 1.);
    let lifted = model.take_preview().expect("lifting recomposites once");
    assert!(
        lifted.pixels().all(|p| p.0 == [0; 4]),
        "the lifted arrow leaves the preview"
    );
    for x in 230..260 {
        model.update_gesture(Point::new(x as f32, 120.), false, 1.);
        assert!(model.take_preview().is_none());
        assert_eq!(
            model.overlay().live_annotation.as_ref(),
            model.document().annotations.last()
        );
    }

    model.finish_gesture();
    let landed = model.take_preview().expect("landing recomposites once");
    assert_eq!(landed, Renderer::new().composite(model.document()));
    assert!(model.overlay().live_annotation.is_none());
}
