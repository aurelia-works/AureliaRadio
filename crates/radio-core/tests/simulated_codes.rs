use radio_core::{Airport, Controller, Frequency, IfrClearance, Phase};

#[test]
fn every_normal_simulated_clearance_has_a_settable_squawk() {
    let airport = Airport::kmco();
    for prefix in ["AAL", "UAL", "DAL", "SWA", "JBU", "N"] {
        for number in 1..1000 {
            let callsign = format!("{prefix}{number}");
            let clearance = IfrClearance::new(&callsign, "KJFK", &airport);
            assert_eq!(clearance.squawk.len(), 4, "{callsign}");
            assert!(
                clearance.squawk.bytes().all(|d| matches!(d, b'0'..=b'7')),
                "{callsign}: impossible transponder code {}",
                clearance.squawk
            );
            assert!(
                !matches!(clearance.squawk.as_str(), "0000" | "1200" | "2000" | "7000" | "7500" | "7600" | "7700"),
                "{callsign}: normal flight got special code {}",
                clearance.squawk
            );
            assert_eq!(clearance.squawk, IfrClearance::new(&callsign, "KJFK", &airport).squawk);
        }
    }
    // The existing demo and its ASR fixtures have a valid assignment already.
    assert_eq!(IfrClearance::new("N123AB", "KJFK", &airport).squawk, "5427");
}

#[test]
fn excessive_frequency_input_is_rejected_without_overflow() {
    for invalid in ["4294967295.450", "4295085.296", "4295085.000", "4295085.118"] {
        assert!(Frequency::parse(invalid).is_none(), "{invalid} must not wrap into the radio band");
    }
    assert_eq!(Frequency::parse(" 121.800 MHz ").unwrap().khz(), 121800);
}

// Exercises the same utterance route used by the typed / spoken composer,
// from clearance delivery to departure. This is not an X-Plane flight.
#[test]
fn synthetic_departures_recover_after_an_impossible_squawk_readback() {
    for number in 1..=100 {
        let callsign = format!("AAL{number}");
        let mut radio = Controller::kmco();
        let clearance = radio.apply_utterance(&format!("{callsign}, request IFR clearance to KJFK"));
        assert!(clearance.accepted, "{callsign}");
        let issued = radio.clearance().unwrap();
        let correct = issued.readback();
        assert!(issued.squawk.bytes().all(|d| matches!(d, b'0'..=b'7')));
        let wrong = correct.replace(&format!("squawk {}", issued.squawk), "squawk 8888");
        let rejected = radio.apply_utterance(&wrong);
        assert!(!rejected.accepted, "{callsign}: {wrong}");
        assert_eq!(rejected.phase, Phase::ClearanceDelivery);
        let handoff = radio.apply_utterance(&correct);
        assert!(handoff.accepted, "{}", handoff.transmission);
        assert_eq!(handoff.phase, Phase::Ground);
        assert_eq!(handoff.next_frequency.unwrap().mhz(), "121.800");
        assert!(radio.apply_utterance(&format!("{callsign}, request taxi")).accepted);
        let taxi = radio.apply_utterance(&format!("{callsign}, taxi to runway 18L via A, B, hold short of runway 18L"));
        assert_eq!(taxi.phase, Phase::Tower);
        assert_eq!(taxi.next_frequency.unwrap().mhz(), "118.450");
        assert!(radio.apply_utterance(&format!("{callsign}, ready for departure")).accepted);
        let takeoff = radio.apply_utterance(&format!("{callsign}, cleared for takeoff runway 18L"));
        assert!(takeoff.accepted);
        assert_eq!(takeoff.phase, Phase::Departure);
        assert!(radio.apply_utterance(&format!("{callsign}, with departure")).accepted);
    }
}
