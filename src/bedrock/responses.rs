//! Bedrock response packet builders

use crate::util::Buffer;

/// Build PlayStatus packet (0x02)
/// Bedrock packet format: VarInt(packet_id) + u32LE(status)
pub fn build_play_status(status: u32) -> Vec<u8> {
    let mut buf = Buffer::new();
    let _ = buf.write_var_int(0x02); // PlayStatus packet ID (VarInt encoded)
    let _ = buf.write_u32_le(status); // status code
    buf.to_vec()
}

/// Build Disconnect packet (0x05)
/// Format: VarInt(packet_id) + SignedVarInt(reason) + Bool(hideReason) + VarString(message) + VarString(filteredMessage)
pub fn build_disconnect(reason: i32, message: &str) -> Vec<u8> {
    let mut buf = Buffer::new();
    let _ = buf.write_var_int(0x05); // Disconnect packet ID (VarInt encoded)
    let _ = buf.write_signed_var_int(reason); // reason code
    let _ = buf.write_bool(false); // hideReason
    let _ = buf.write_var_string(message); // message
    let _ = buf.write_var_string(message); // filteredMessage (same as message)
    buf.to_vec()
}

/// Protocol version where `NetworkSettingsPacket` added the `SctpRecoveryProfile` field.
pub const NETWORK_SETTINGS_SCTP_RECOVERY_PROFILE_PROTOCOL: u32 = 2259;

/// Build NetworkSettings packet (0x8f) for the latest supported protocol.
pub fn build_network_settings() -> Vec<u8> {
    build_network_settings_for_protocol(crate::bedrock::get_latest_protocol() as u32)
}

/// Build NetworkSettings packet (0x8f) for a specific client protocol.
/// Format:
/// - VarInt(packet_id)
/// - LShort(compression_threshold)
/// - LShort(compression_algo)
/// - Bool(throttle)
/// - Byte(throttle_threshold)
/// - LFloat(throttle_rate)
/// - Byte(sctp_recovery_profile) [protocol >= 2259: 0 = Default, 1 = Fast, 2 = Balanced]
pub fn build_network_settings_for_protocol(protocol: u32) -> Vec<u8> {
    let mut buf = Buffer::new();
    let _ = buf.write_var_int(0x8f); // NetworkSettings packet ID (VarInt encoded)
    let _ = buf.write_u16_le(1); // compress batches of 1 byte or larger
    let _ = buf.write_u16_le(0); // compression algorithm (0 = zlib)
    let _ = buf.write_bool(false); // client throttle enabled
    let _ = buf.write_u8(0); // client throttle threshold
    let _ = buf.write_f32_le(0.0); // client throttle rate
    if protocol >= NETWORK_SETTINGS_SCTP_RECOVERY_PROFILE_PROTOCOL {
        let _ = buf.write_u8(0); // SctpRecoveryProfile::Default
    }
    buf.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_settings_includes_sctp_recovery_profile_for_2259_plus() {
        let legacy = build_network_settings_for_protocol(2225);
        let latest = build_network_settings_for_protocol(2259);
        assert_eq!(legacy.len(), 12);
        assert_eq!(latest.len(), 13);
        assert_eq!(&latest[..12], legacy.as_slice());
        assert_eq!(latest[12], 0);
    }
}
