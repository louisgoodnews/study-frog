use super::*;

#[test]
pub(super) fn model_open_crop_and_close_split_messages() {
    let mut model = Model {
        state: State {
            now: 50.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let anchor = PdfCropAnchor {
        path: "book.pdf".into(),
        page: 7,
        x: 50.0,
        y: 60.0,
        w: 120.0,
        h: 140.0,
    };

    let fx = apply(&mut model, Msg::Pdf(PdfMsg::OpenCrop(anchor.clone())));
    assert_eq!(fx, vec![Effect::Pdf(PdfEffect::Open("book.pdf".into()))]);
    assert!(model.state.split_pdf.active);
    assert_eq!(model.state.split_pdf.anchor, Some(anchor));

    apply(&mut model, Msg::Pdf(PdfMsg::CloseSplit));
    assert!(!model.state.split_pdf.active);
}
