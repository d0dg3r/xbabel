use super::*;

fn palette_hex(color: SurfaceColor) -> u32 {
    match color {
        SurfaceColor::Opaque(hex) => hex,
        SurfaceColor::Wash(hex) => hex,
    }
}

fn open_type_weight_class(bytes: &[u8]) -> u16 {
    let table_count = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
    for index in 0..table_count {
        let offset = 12 + index * 16;
        if &bytes[offset..offset + 4] == b"OS/2" {
            let table_offset =
                u32::from_be_bytes(bytes[offset + 8..offset + 12].try_into().unwrap()) as usize;
            return u16::from_be_bytes([bytes[table_offset + 4], bytes[table_offset + 5]]);
        }
    }
    panic!("OS/2 table missing");
}

mod avatar;
mod calendar;
mod calendar_month;
mod calendar_time_grid;
mod calls;
mod controls;
mod conversation;
mod drafts;
mod settings;
mod shell;
mod surface;
mod surface_2;
mod today;
