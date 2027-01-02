use radio_core::{Controller, Phase, PilotRequest};

#[test]
fn missing_button_fields_cannot_create_or_replace_a_clearance() {
    let mut controller = Controller::kmco();
    // The desktop's Request clearance button submits these fields directly.
    // Empty/whitespace input is possible even when the intent parser would refuse it.
    for (callsign, destination) in [("", "KJFK"), ("  ", "KJFK"), ("N123AB", ""), ("N123AB", "\t  "), ("...", "KJFK"), ("N123AB", "...")] {
        let response = controller.handle(PilotRequest::Clearance {
            callsign: callsign.to_owned(),
            destination: destination.to_owned(),
        });
        assert!(!response.accepted, "{} -> {}", callsign, response.transmission);
        assert_eq!(controller.phase(), Phase::ClearanceDelivery);
        assert!(controller.clearance().is_none());
        assert!(response.next_frequency.is_none());
    }

    let issued = controller.apply_utterance("N123AB, request IFR clearance to KJFK");
    assert!(issued.accepted);
    let original = controller.clearance().unwrap().clone();
    let retry = controller.handle(PilotRequest::Clearance {
        callsign: " ".into(),
        destination: "KMIA".into(),
    });
    assert!(!retry.accepted);
    assert_eq!(controller.clearance(), Some(&original));
    assert!(controller.apply_utterance(&original.readback()).accepted);
}
