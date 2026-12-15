use vision_core::{Bbox, DescribeOptions, Frame, MaskFormat};

#[test]
fn bbox_maps_thousand_scale_to_pixels() {
    let b = Bbox { x1: 0, y1: 0, x2: 1000, y2: 500 };
    assert_eq!(b.to_pixels(640, 480), (0.0, 0.0, 640.0, 240.0));
}

#[test]
fn frame_rejects_mismatched_rgb_len() {
    assert!(Frame::new(2, 2, vec![0; 11]).is_err());
}

#[test]
fn options_json_is_stable_and_ordered() {
    let opts = DescribeOptions {
        sections: vec!["objects".into()],
        fields: vec!["bbox".into()],
        mask_format: MaskFormat::Polygons,
        form: Some(serde_json::json!({"sign": {"enum": ["stop", "yield"]}})),
        ..Default::default()
    };
    assert_eq!(
        opts.to_json(),
        r#"{"sections":["objects"],"fields":["bbox"],"mask_format":"polygons","form":{"sign":{"enum":["stop","yield"]}}}"#
    );
}

#[test]
fn bbox_deserializes_from_array() {
    let o: vision_core::Object =
        serde_json::from_str(r#"{"id":4,"name":"car","bbox":[1,2,3,4],"score":0.5}"#).unwrap();
    assert_eq!(o.bbox, Some(Bbox { x1: 1, y1: 2, x2: 3, y2: 4 }));
}
