//! Structured BK100 Pro user.dat schema and builder derived from fixtures/user.dat.

use std::collections::BTreeSet;

use crate::user_dat::{
    serialize_user_dat, UserRecord, PRIVILEGE_EMPLOYEE, PRIVILEGE_SUPER_ADMIN, USER_RECORD_SIZE,
};
use crate::CoreError;

/// Hardware-verified defaults observed in physical BK100 Pro user.dat dumps.
pub const DEFAULT_GROUP: u8 = 1;
pub const DEFAULT_TIMEZONES: [u16; 4] = [0, 0, 0, 0];
pub const DEFAULT_PRIVILEGE: u8 = PRIVILEGE_EMPLOYEE;
pub const DEFAULT_CARD: u32 = 0;

/// Embedded copy of the structured JSON specification kept in sync with fixtures/user.dat.
pub const USER_DAT_TEMPLATE_JSON: &str = include_str!("../../../fixtures/user_dat_template.json");

/// Field layout metadata for one slice of the 72-byte BK100 Pro user.dat record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserFieldSpec {
    pub name: &'static str,
    pub hardware_name: &'static str,
    pub offset: usize,
    pub length: usize,
    pub encoding: &'static str,
}

/// Exact 72-byte (<HB8s24sIB8s24s) binary specification verified against fixtures/user.dat.
pub const BK100_USER_RECORD_SCHEMA: [UserFieldSpec; 8] = [
    UserFieldSpec {
        name: "uid",
        hardware_name: "PIN",
        offset: 0,
        length: 2,
        encoding: "u16_le",
    },
    UserFieldSpec {
        name: "privilege",
        hardware_name: "Privilege",
        offset: 2,
        length: 1,
        encoding: "u8",
    },
    UserFieldSpec {
        name: "password",
        hardware_name: "Password",
        offset: 3,
        length: 8,
        encoding: "ascii_zero_padded",
    },
    UserFieldSpec {
        name: "name",
        hardware_name: "Name",
        offset: 11,
        length: 24,
        encoding: "utf8_nul_terminated",
    },
    UserFieldSpec {
        name: "card",
        hardware_name: "Card",
        offset: 35,
        length: 4,
        encoding: "u32_le",
    },
    UserFieldSpec {
        name: "group",
        hardware_name: "Group",
        offset: 39,
        length: 1,
        encoding: "u8",
    },
    UserFieldSpec {
        name: "timezones",
        hardware_name: "TimeZones",
        offset: 40,
        length: 8,
        encoding: "u16_le[4]",
    },
    UserFieldSpec {
        name: "user_id",
        hardware_name: "PIN2",
        offset: 48,
        length: 24,
        encoding: "ascii_nul_terminated",
    },
];

/// Structured builder for creating a brand-new BK100 Pro user.dat from scratch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserDatTemplate {
    pub schema_version: u32,
    pub device_model: String,
    pub record_size: usize,
    pub users: Vec<UserRecord>,
}

impl Default for UserDatTemplate {
    fn default() -> Self {
        Self::blank()
    }
}

impl UserDatTemplate {
    /// Start an empty hardware-compliant user.dat ready for manual additions or CSV import.
    pub fn blank() -> Self {
        Self {
            schema_version: 1,
            device_model: "ZKTeco BK100 Pro".to_string(),
            record_size: USER_RECORD_SIZE,
            users: Vec::new(),
        }
    }

    /// Construct a hardware-compliant UserRecord using verified BK100 Pro defaults.
    pub fn new_record(uid: u16, user_id: &str, name: &str, privilege: u8) -> UserRecord {
        let safe_priv = if privilege == PRIVILEGE_SUPER_ADMIN {
            PRIVILEGE_SUPER_ADMIN
        } else {
            PRIVILEGE_EMPLOYEE
        };
        UserRecord {
            uid,
            privilege: safe_priv,
            password: String::new(),
            name: name.trim().to_string(),
            card: DEFAULT_CARD,
            group: DEFAULT_GROUP,
            timezones: DEFAULT_TIMEZONES,
            user_id: user_id.trim().to_string(),
        }
    }

    /// Append a new employee with an auto-assigned sequential internal UID (starting at 1).
    pub fn push_employee(
        &mut self,
        user_id: &str,
        name: &str,
        privilege: u8,
        password: &str,
        card: u32,
    ) -> Result<&UserRecord, CoreError> {
        let next_uid = self.next_uid()?;
        let mut rec = Self::new_record(next_uid, user_id, name, privilege);
        rec.password = password.trim().to_string();
        rec.card = card;
        // Validate encoding immediately so invalid byte lengths fail early.
        let _ = rec.to_bytes()?;
        self.users.push(rec);
        Ok(self.users.last().expect("just pushed"))
    }

    /// Compute the next unused sequential UID starting from 1.
    pub fn next_uid(&self) -> Result<u16, CoreError> {
        let used: BTreeSet<u16> = self.users.iter().map(|u| u.uid).collect();
        let max_used = used.iter().copied().max().unwrap_or(0);
        if max_used < u16::MAX {
            return Ok(max_used + 1);
        }
        (1..=u16::MAX)
            .find(|uid| !used.contains(uid))
            .ok_or_else(|| CoreError::Validation("All 65535 internal UID slots are full.".to_string()))
    }

    /// Serialize this template into exact N * 72-byte user.dat binary payload.
    pub fn to_bytes(&self) -> Result<Vec<u8>, CoreError> {
        serialize_user_dat(&self.users)
    }
}

/// Verify that BK100_USER_RECORD_SCHEMA covers bytes 0..72 contiguously with no gaps.
pub fn schema_total_bytes() -> usize {
    let mut cursor = 0usize;
    for field in BK100_USER_RECORD_SCHEMA {
        debug_assert_eq!(field.offset, cursor);
        cursor += field.length;
    }
    cursor
}
