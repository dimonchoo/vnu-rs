//! Port of `org.w3c.css.properties.css3.fontface.CssFontLanguageOverride`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "font-language-override";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["normal"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `org.w3c.css.values.external.OpenTypeLanguageSystemTag.deprecated_tags`.
pub const DEPRECATED_TAGS: &[&str] = &["DHV "];

/// `org.w3c.css.values.external.OpenTypeLanguageSystemTag.tags`, in Java's
/// order. It is not fully sorted, so lookups use [`java_binary_search`].
#[rustfmt::skip]
pub const TAGS: &[&str] = &[
    "ABA ", "ABK ", "ACH ", "ACR ", "ADY ", "AFK ", "AFR ", "AGW ", "AIO ", "AKA ",
    "AKB ", "ALS ", "ALT ", "AMH ", "ANG ", "APPH", "ARA ", "ARG ", "ARI ", "ARK ",
    "ASM ", "AST ", "ATH ", "AVN ", "AVR ", "AWA ", "AYM ", "AZB ", "AZE ", "BAD ",
    "BAD0", "BAG ", "BAL ", "BAN ", "BAR ", "BAU ", "BBC ", "BBR ", "BCH ", "BCR ",
    "BDY ", "BEL ", "BEM ", "BEN ", "BGC ", "BGQ ", "BGR ", "BHI ", "BHO ", "BIK ",
    "BIL ", "BIS ", "BJJ ", "BKF ", "BLI ", "BLK ", "BLN ", "BLT ", "BMB ", "BML ",
    "BOS ", "BPY ", "BRE ", "BRH ", "BRI ", "BRM ", "BRX ", "BSH ", "BSK ", "BTD ",
    "BTI ", "BTK ", "BTM ", "BTS ", "BTX ", "BTZ ", "BUG ", "BYV ", "CAK ", "CAT ",
    "CBK ", "CCHN", "CEB ", "CGG ", "CHA ", "CHE ", "CHG ", "CHH ", "CHI ", "CHK ",
    "CHK0", "CHO ", "CHP ", "CHR ", "CHU ", "CHY ", "CJA ", "CJM ", "CMR ", "COP ",
    "COR ", "COS ", "CPP ", "CRE ", "CRR ", "CRT ", "CSB ", "CSL ", "CSY ", "CTG ",
    "CTT ", "CUK ", "DAG ", "DAN ", "DAR ", "DAX ", "DCR ", "DEU ", "DGO ", "DGR ",
    "DHG ", "DHV ", "DIQ ", "DIV ", "DJR ", "DJR0", "DNG ", "DNJ ", "DNK ", "DRI ",
    "DUJ ", "DUN ", "DZN ", "EBI ", "ECR ", "EDO ", "EFI ", "ELL ", "EMK ", "ENG ",
    "ERZ ", "ESP ", "ESU ", "ETI ", "EUQ ", "EVK ", "EVN ", "EWE ", "FAN ", "FAN0",
    "FAR ", "FAT ", "FIN ", "FJI ", "FLE ", "FMP ", "FNE ", "FON ", "FOS ", "FRA ",
    "FRC ", "FRI ", "FRL ", "FRP ", "FTA ", "FUL ", "FUV ", "GAD ", "GAE ", "GAG ",
    "GAL ", "GAR ", "GAW ", "GEZ ", "GIH ", "GIL ", "GIL0", "GKP ", "GLK ", "GMZ ",
    "GNN ", "GOG ", "GON ", "GRN ", "GRO ", "GUA ", "GUC ", "GUF ", "GUJ ", "GUZ ",
    "HAI ", "HAI0", "HAL ", "HAR ", "HAU ", "HAW ", "HAY ", "HAZ ", "HBN ", "HEI ",
    "HER ", "HIL ", "HIN ", "HMA ", "HMD ", "HMN ", "HMO ", "HMZ ", "HND ", "HO  ",
    "HRI ", "HRV ", "HUN ", "HYE ", "HYE0", "IBA ", "IBB ", "IBO ", "IDO ", "IJO ",
    "ILE ", "ILO ", "INA ", "IND ", "ING ", "INU ", "IPK ", "IPPH", "IRI ", "IRT ",
    "IRU ", "ISL ", "ISM ", "ITA ", "IWR ", "JAM ", "JAN ", "JAV ", "JBO ", "JCT ",
    "JII ", "JUD ", "JUL ", "KAB ", "KAB0", "KAC ", "KAL ", "KAN ", "KAR ", "KAT ",
    "KAW ", "KAZ ", "KDE ", "KEA ", "KEB ", "KEK ", "KGE ", "KHA ", "KHK ", "KHM ",
    "KHS ", "KHT ", "KHV ", "KHW ", "KIK ", "KIR ", "KIS ", "KIU ", "KJD ", "KJP ",
    "KJZ ", "KKN ", "KLM ", "KMB ", "KMN ", "KMO ", "KMS ", "KMZ ", "KNR ", "KOD ",
    "KOH ", "KOK ", "KOM ", "KON ", "KON0", "KOP ", "KOR ", "KOS ", "KOZ ", "KPL ",
    "KRI ", "KRK ", "KRL ", "KRM ", "KRN ", "KRT ", "KSH ", "KSH0", "KSI ", "KSM ",
    "KSW ", "KUA ", "KUI ", "KUL ", "KUM ", "KUR ", "KUU ", "KUY ", "KWK ", "KYK ",
    "KYU ", "LAD ", "LAH ", "LAK ", "LAM ", "LAO ", "LAT ", "LAZ ", "LCR ", "LDK ",
    "LEF ", "LEZ ", "LIJ ", "LIM ", "LIN ", "LIS ", "LJP ", "LKI ", "LMA ", "LMB ",
    "LMO ", "LMW ", "LOM ", "LPO ", "LRC ", "LSB ", "LSM ", "LTH ", "LTZ ", "LUA ",
    "LUB ", "LUG ", "LUH ", "LUO ", "LVI ", "MAD ", "MAG ", "MAH ", "MAJ ", "MAK ",
    "MAL ", "MAM ", "MAN ", "MAP ", "MAR ", "MAW ", "MBN ", "MBO ", "MCH ", "MCR ",
    "MDE ", "MDR ", "MEN ", "MER ", "MFA ", "MFE ", "MIN ", "MIZ ", "MKD ", "MKR ",
    "MKW ", "MLE ", "MLG ", "MLN ", "MLR ", "MLY ", "MND ", "MNG ", "MNI ", "MNK ",
    "MNX ", "MOH ", "MOK ", "MOL ", "MON ", "MOR ", "MOS ", "MRI ", "MTH ", "MTS ",
    "MUN ", "MUS ", "MWL ", "MWW ", "MYN ", "MZN ", "NAG ", "NAH ", "NAN ", "NAP ",
    "NAS ", "NAU ", "NAV ", "NCR ", "NDB ", "NDC ", "NDG ", "NDS ", "NEP ", "NEW ",
    "NGA ", "NGR ", "NHC ", "NIS ", "NIU ", "NKL ", "NKO ", "NLD ", "NOE ", "NOG ",
    "NOR ", "NOV ", "NSM ", "NSO ", "NTA ", "NTO ", "NYM ", "NYN ", "NZA ", "OCI ",
    "OCR ", "OJB ", "ORI ", "ORO ", "OSS ", "PAA ", "PAG ", "PAL ", "PAM ", "PAN ",
    "PAP ", "PAP0", "PAS ", "PAU ", "PCC ", "PCD ", "PDC ", "PGR ", "PHK ", "PIH ",
    "PIL ", "PLG ", "PLK ", "PMS ", "PNB ", "POH ", "PON ", "PRO ", "PTG ", "PWO ",
    "QIN ", "QUC ", "QUH ", "QUZ ", "QVI ", "QWH ", "RAJ ", "RAR ", "RBU ", "RCR ",
    "REJ ", "RIA ", "RHG ", "RIF ", "RIT ", "RKW ", "RMS ", "RMY ", "ROM ", "ROY ",
    "RSY ", "RTM ", "RUA ", "RUN ", "RUP ", "RUS ", "SAD ", "SAN ", "SAS ", "SAT ",
    "SAY ", "SCN ", "SCO ", "SCS ", "SEK ", "SEL ", "SFM ", "SGA ", "SGO ", "SGS ",
    "SHI ", "SHN ", "SIB ", "SID ", "SIG ", "SKS ", "SKY ", "SLA ", "SLV ", "SML ",
    "SMO ", "SNA ", "SNA0", "SND ", "SNH ", "SNK ", "SOG ", "SOP ", "SOT ", "SQI ",
    "SRB ", "SRD ", "SRK ", "SRR ", "SSL ", "SSM ", "STQ ", "SUK ", "SUN ", "SUR ",
    "SVA ", "SVE ", "SWA ", "SWK ", "SWZ ", "SXT ", "SXU ", "SYL ", "SYR ", "SYRE",
    "SYRJ", "SYRN", "SZL ", "TAB ", "TAJ ", "TAM ", "TAT ", "TCR ", "TDD ", "TEL ",
    "TET ", "TGL ", "TGN ", "TGR ", "TGY ", "THA ", "THT ", "TIB ", "TIV ", "TKM ",
    "TLI ", "TMH ", "TMN ", "TNA ", "TNE ", "TNG ", "TOD ", "TOD0", "TPI ", "TRK ",
    "TSG ", "TSJ ", "TUA ", "TUL ", "TUM ", "TUV ", "TVL ", "TWI ", "TYZ ", "TZM ",
    "TZO ", "UDM ", "UKR ", "UMB ", "URD ", "USB ", "UYG ", "UZB ", "VEC ", "VEN ",
    "VIT ", "VOL ", "VRO ", "WA  ", "WAG ", "WAR ", "WCI ", "WCR ", "WEL ", "WLF ",
    "WLN ", "WTM ", "XBD ", "XHS ", "XJB ", "XKF ", "XOG ", "XPE ", "XUB ", "XUJ ",
    "YAK ", "YAO ", "YAP ", "YBA ", "YCR ", "YGP ", "YIC ", "YIM ", "YNA ", "YWQ ",
    "ZEA ", "ZGH ", "ZHA ", "ZHH ", "ZHP ", "ZHS ", "ZHT ", "ZHTM", "ZND ", "ZUL ",
    "ZZA ",
];

/// `Arrays.binarySearch(String[], key) >= 0`, with Java's exact probe order
/// (the table is not fully sorted) and `String.compareTo` (UTF-16 order).
pub fn java_binary_search(table: &[&str], key: &str) -> bool {
    let (mut low, mut high) = (0i64, table.len() as i64 - 1);
    while low <= high {
        let mid = ((low + high) as u64 >> 1) as usize;
        match table[mid].encode_utf16().cmp(key.encode_utf16()) {
            std::cmp::Ordering::Less => low = mid as i64 + 1,
            std::cmp::Ordering::Greater => high = mid as i64 - 1,
            std::cmp::Ordering::Equal => return true,
        }
    }
    false
}

/// The OpenType tag of a `<string>` (`"abc"` -> `ABC `): `None` when the
/// string (with its quotes) is not 4 to 6 UTF-16 units long.
fn string_tag(s: &str) -> Option<String> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let l = units.len();
    if !(4..=6).contains(&l) {
        return None;
    }
    let mut tag = String::from_utf16_lossy(&units[1..l - 1]).to_uppercase();
    match tag.encode_utf16().count() {
        1 => tag.push_str("   "),
        2 => tag.push_str("  "),
        3 => tag.push(' '),
        _ => {}
    }
    Some(tag)
}

/// A `<string>` value: an OpenType language system tag from [`TAGS`]
/// (deprecated tags only warn).
pub fn check_string_tag(val: &CssValue) -> Result<(), InvalidParam> {
    match string_tag(&val.get_string()?.to_string()) {
        Some(tag) if java_binary_search(TAGS, &tag) => Ok(()),
        _ => Err(value_error(val, NAME)),
    }
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_STRING => check_string_tag(&val)?,
        types::CSS_IDENT if get_allowed_ident(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_follow_java_binary_search() {
        assert_eq!(TAGS.len(), 631);
        assert!(java_binary_search(TAGS, "ENG "));
        assert!(java_binary_search(TAGS, "APPH"));
        assert!(!java_binary_search(TAGS, "XXXX"));
        assert_eq!(string_tag("\"en\"").as_deref(), Some("EN  "));
        assert_eq!(string_tag("\"\""), None);
    }
}
