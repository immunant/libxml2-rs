use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:22"]
pub mod chvalid_h {
    #[c2rust::src_loc = "42:1"]
    pub type xmlChRangeGroup = _xmlChRangeGroup;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "44:8"]
    pub struct _xmlChRangeGroup {
        pub nbShortRange: std::ffi::c_int,
        pub nbLongRange: std::ffi::c_int,
        pub shortRange: *const xmlChSRange,
        pub longRange: *const xmlChLRange,
    }
    #[c2rust::src_loc = "35:1"]
    pub type xmlChLRange = _xmlChLRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "37:8"]
    pub struct _xmlChLRange {
        pub low: std::ffi::c_uint,
        pub high: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlChSRange = _xmlChSRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "30:8"]
    pub struct _xmlChSRange {
        pub low: std::ffi::c_ushort,
        pub high: std::ffi::c_ushort,
    }
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlCharInRange(
            val: std::ffi::c_uint,
            group: *const xmlChRangeGroup,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:19"]
pub mod string_h {
    extern "C" {
        #[c2rust::src_loc = "156:1"]
        pub fn strcmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:19"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange,
};
use self::string_h::strcmp;
#[c2rust::src_loc = "24:1"]
pub type xmlIntFunc = unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "31:9"]
pub struct xmlUnicodeNameTable {
    pub table: *const xmlUnicodeRange,
    pub numentries: std::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "26:9"]
pub struct xmlUnicodeRange {
    pub rangename: *const std::ffi::c_char,
    pub func: Option<xmlIntFunc>,
}
#[c2rust::src_loc = "39:30"]
static mut xmlUnicodeBlocks: [xmlUnicodeRange; 128] = unsafe {
    [
        {
            let mut init = xmlUnicodeRange {
                rangename: b"AegeanNumbers\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsAegeanNumbers
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"AlphabeticPresentationForms\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsAlphabeticPresentationForms
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Arabic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsArabic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"ArabicPresentationForms-A\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsArabicPresentationFormsA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"ArabicPresentationForms-B\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsArabicPresentationFormsB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Armenian\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsArmenian as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Arrows\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsArrows as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"BasicLatin\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBasicLatin as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Bengali\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBengali as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"BlockElements\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBlockElements
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Bopomofo\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBopomofo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"BopomofoExtended\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBopomofoExtended
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"BoxDrawing\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBoxDrawing as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"BraillePatterns\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBraillePatterns
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Buhid\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsBuhid as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"ByzantineMusicalSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsByzantineMusicalSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKCompatibility\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKCompatibility
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKCompatibilityForms\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKCompatibilityForms
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKCompatibilityIdeographs\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKCompatibilityIdeographs
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKCompatibilityIdeographsSupplement\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKCompatibilityIdeographsSupplement
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKRadicalsSupplement\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKRadicalsSupplement
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKSymbolsandPunctuation\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKSymbolsandPunctuation
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKUnifiedIdeographs\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKUnifiedIdeographs
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKUnifiedIdeographsExtensionA\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKUnifiedIdeographsExtensionA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CJKUnifiedIdeographsExtensionB\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCJKUnifiedIdeographsExtensionB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Cherokee\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCherokee as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CombiningDiacriticalMarks\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCombiningDiacriticalMarks
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CombiningDiacriticalMarksforSymbols\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCombiningDiacriticalMarksforSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CombiningHalfMarks\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCombiningHalfMarks
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CombiningMarksforSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCombiningMarksforSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"ControlPictures\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsControlPictures
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CurrencySymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCurrencySymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CypriotSyllabary\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCypriotSyllabary
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Cyrillic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCyrillic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"CyrillicSupplement\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCyrillicSupplement
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Deseret\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsDeseret as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Devanagari\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsDevanagari as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Dingbats\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsDingbats as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"EnclosedAlphanumerics\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsEnclosedAlphanumerics
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"EnclosedCJKLettersandMonths\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsEnclosedCJKLettersandMonths
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Ethiopic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsEthiopic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"GeneralPunctuation\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGeneralPunctuation
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"GeometricShapes\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGeometricShapes
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Georgian\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGeorgian as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Gothic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGothic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Greek\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGreek as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"GreekExtended\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGreekExtended
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"GreekandCoptic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGreekandCoptic
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Gujarati\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGujarati as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Gurmukhi\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsGurmukhi as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HalfwidthandFullwidthForms\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHalfwidthandFullwidthForms
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HangulCompatibilityJamo\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHangulCompatibilityJamo
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HangulJamo\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHangulJamo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HangulSyllables\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHangulSyllables
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Hanunoo\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHanunoo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Hebrew\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHebrew as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HighPrivateUseSurrogates\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHighPrivateUseSurrogates
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"HighSurrogates\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHighSurrogates
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Hiragana\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsHiragana as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"IPAExtensions\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsIPAExtensions
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"IdeographicDescriptionCharacters\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsIdeographicDescriptionCharacters
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Kanbun\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKanbun as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"KangxiRadicals\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKangxiRadicals
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Kannada\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKannada as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Katakana\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKatakana as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"KatakanaPhoneticExtensions\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKatakanaPhoneticExtensions
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Khmer\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKhmer as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"KhmerSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsKhmerSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Lao\0" as *const u8 as *const std::ffi::c_char,
                func: Some(xmlUCSIsLao as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Latin-1Supplement\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLatin1Supplement
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LatinExtended-A\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLatinExtendedA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LatinExtended-B\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLatinExtendedB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LatinExtendedAdditional\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLatinExtendedAdditional
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LetterlikeSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLetterlikeSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Limbu\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLimbu as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LinearBIdeograms\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLinearBIdeograms
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LinearBSyllabary\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLinearBSyllabary
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"LowSurrogates\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsLowSurrogates
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Malayalam\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMalayalam as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MathematicalAlphanumericSymbols\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMathematicalAlphanumericSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MathematicalOperators\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMathematicalOperators
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MiscellaneousMathematicalSymbols-A\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMiscellaneousMathematicalSymbolsA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MiscellaneousMathematicalSymbols-B\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMiscellaneousMathematicalSymbolsB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MiscellaneousSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMiscellaneousSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MiscellaneousSymbolsandArrows\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMiscellaneousSymbolsandArrows
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MiscellaneousTechnical\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMiscellaneousTechnical
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Mongolian\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMongolian as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"MusicalSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMusicalSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Myanmar\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsMyanmar as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"NumberForms\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsNumberForms as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Ogham\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsOgham as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"OldItalic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsOldItalic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"OpticalCharacterRecognition\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsOpticalCharacterRecognition
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Oriya\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsOriya as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Osmanya\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsOsmanya as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"PhoneticExtensions\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsPhoneticExtensions
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"PrivateUse\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsPrivateUse as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"PrivateUseArea\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsPrivateUseArea
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Runic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsRunic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Shavian\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsShavian as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Sinhala\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSinhala as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SmallFormVariants\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSmallFormVariants
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SpacingModifierLetters\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSpacingModifierLetters
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Specials\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSpecials as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SuperscriptsandSubscripts\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSuperscriptsandSubscripts
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SupplementalArrows-A\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSupplementalArrowsA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SupplementalArrows-B\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSupplementalArrowsB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SupplementalMathematicalOperators\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSupplementalMathematicalOperators
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SupplementaryPrivateUseArea-A\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSupplementaryPrivateUseAreaA
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"SupplementaryPrivateUseArea-B\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSupplementaryPrivateUseAreaB
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Syriac\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsSyriac as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Tagalog\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTagalog as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Tagbanwa\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTagbanwa as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Tags\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTags as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"TaiLe\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTaiLe as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"TaiXuanJingSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTaiXuanJingSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Tamil\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTamil as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Telugu\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTelugu as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Thaana\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsThaana as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Thai\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsThai as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Tibetan\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsTibetan as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Ugaritic\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsUgaritic as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"UnifiedCanadianAboriginalSyllabics\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsUnifiedCanadianAboriginalSyllabics
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"VariationSelectors\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsVariationSelectors
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"VariationSelectorsSupplement\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsVariationSelectorsSupplement
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"YiRadicals\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsYiRadicals as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"YiSyllables\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsYiSyllables as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"YijingHexagramSymbols\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsYijingHexagramSymbols
                        as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
    ]
};
#[c2rust::src_loc = "169:24"]
static mut xmlUnicodeCats: [xmlUnicodeRange; 36] = unsafe {
    [
        {
            let mut init = xmlUnicodeRange {
                rangename: b"C\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatC as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Cc\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatCc as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Cf\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatCf as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Co\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatCo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Cs\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatCs as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"L\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatL as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Ll\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatLl as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Lm\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatLm as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Lo\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatLo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Lt\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatLt as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Lu\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatLu as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"M\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatM as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Mc\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatMc as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Me\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatMe as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Mn\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatMn as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"N\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatN as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Nd\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatNd as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Nl\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatNl as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"No\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatNo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"P\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatP as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Pc\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPc as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Pd\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPd as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Pe\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPe as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Pf\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPf as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Pi\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPi as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Po\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Ps\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatPs as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"S\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatS as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Sc\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatSc as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Sk\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatSk as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Sm\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatSm as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"So\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatSo as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Z\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatZ as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Zl\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatZl as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Zp\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatZp as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
        {
            let mut init = xmlUnicodeRange {
                rangename: b"Zs\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlUCSIsCatZs as unsafe extern "C" fn(std::ffi::c_int) -> std::ffi::c_int,
                ),
            };
            init
        },
    ]
};
#[c2rust::src_loc = "207:26"]
static mut xmlCS: [xmlChSRange; 18] = [
    {
        let mut init = _xmlChSRange {
            low: 0 as std::ffi::c_ushort,
            high: 0x1f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7f as std::ffi::c_ushort,
            high: 0x9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xad as std::ffi::c_ushort,
            high: 0xad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x600 as std::ffi::c_ushort,
            high: 0x603 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6dd as std::ffi::c_ushort,
            high: 0x6dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x70f as std::ffi::c_ushort,
            high: 0x70f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b4 as std::ffi::c_ushort,
            high: 0x17b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x200b as std::ffi::c_ushort,
            high: 0x200f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x202a as std::ffi::c_ushort,
            high: 0x202e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2060 as std::ffi::c_ushort,
            high: 0x2063 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x206a as std::ffi::c_ushort,
            high: 0x206f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd800 as std::ffi::c_ushort,
            high: 0xd800 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdb7f as std::ffi::c_ushort,
            high: 0xdb80 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdbff as std::ffi::c_ushort,
            high: 0xdc00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdfff as std::ffi::c_ushort,
            high: 0xe000 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf8ff as std::ffi::c_ushort,
            high: 0xf8ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfeff as std::ffi::c_ushort,
            high: 0xfeff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfff9 as std::ffi::c_ushort,
            high: 0xfffb as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "212:26"]
static mut xmlCL: [xmlChLRange; 7] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d173 as std::ffi::c_uint,
            high: 0x1d17a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0001 as std::ffi::c_uint,
            high: 0xe0001 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0020 as std::ffi::c_uint,
            high: 0xe007f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xf0000 as std::ffi::c_uint,
            high: 0xf0000 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xffffd as std::ffi::c_uint,
            high: 0xffffd as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x100000 as std::ffi::c_uint,
            high: 0x100000 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10fffd as std::ffi::c_uint,
            high: 0x10fffd as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "215:24"]
static mut xmlCG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 18 as std::ffi::c_int,
            nbLongRange: 7 as std::ffi::c_int,
            shortRange: xmlCS.as_ptr(),
            longRange: xmlCL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "217:26"]
static mut xmlCfS: [xmlChSRange; 11] = [
    {
        let mut init = _xmlChSRange {
            low: 0xad as std::ffi::c_ushort,
            high: 0xad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x600 as std::ffi::c_ushort,
            high: 0x603 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6dd as std::ffi::c_ushort,
            high: 0x6dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x70f as std::ffi::c_ushort,
            high: 0x70f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b4 as std::ffi::c_ushort,
            high: 0x17b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x200b as std::ffi::c_ushort,
            high: 0x200f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x202a as std::ffi::c_ushort,
            high: 0x202e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2060 as std::ffi::c_ushort,
            high: 0x2063 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x206a as std::ffi::c_ushort,
            high: 0x206f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfeff as std::ffi::c_ushort,
            high: 0xfeff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfff9 as std::ffi::c_ushort,
            high: 0xfffb as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "221:26"]
static mut xmlCfL: [xmlChLRange; 3] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d173 as std::ffi::c_uint,
            high: 0x1d17a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0001 as std::ffi::c_uint,
            high: 0xe0001 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0020 as std::ffi::c_uint,
            high: 0xe007f as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "223:24"]
static mut xmlCfG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 11 as std::ffi::c_int,
            nbLongRange: 3 as std::ffi::c_int,
            shortRange: xmlCfS.as_ptr(),
            longRange: xmlCfL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "225:26"]
static mut xmlLS: [xmlChSRange; 279] = [
    {
        let mut init = _xmlChSRange {
            low: 0x41 as std::ffi::c_ushort,
            high: 0x5a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x61 as std::ffi::c_ushort,
            high: 0x7a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaa as std::ffi::c_ushort,
            high: 0xaa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5 as std::ffi::c_ushort,
            high: 0xb5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba as std::ffi::c_ushort,
            high: 0xba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc0 as std::ffi::c_ushort,
            high: 0xd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd8 as std::ffi::c_ushort,
            high: 0xf6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf8 as std::ffi::c_ushort,
            high: 0x236 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x250 as std::ffi::c_ushort,
            high: 0x2c1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c6 as std::ffi::c_ushort,
            high: 0x2d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e0 as std::ffi::c_ushort,
            high: 0x2e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ee as std::ffi::c_ushort,
            high: 0x2ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x37a as std::ffi::c_ushort,
            high: 0x37a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x386 as std::ffi::c_ushort,
            high: 0x386 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x388 as std::ffi::c_ushort,
            high: 0x38a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x38c as std::ffi::c_ushort,
            high: 0x38c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x38e as std::ffi::c_ushort,
            high: 0x3a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3a3 as std::ffi::c_ushort,
            high: 0x3ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d0 as std::ffi::c_ushort,
            high: 0x3f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f7 as std::ffi::c_ushort,
            high: 0x3fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x400 as std::ffi::c_ushort,
            high: 0x481 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48a as std::ffi::c_ushort,
            high: 0x4ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d0 as std::ffi::c_ushort,
            high: 0x4f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f8 as std::ffi::c_ushort,
            high: 0x4f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x500 as std::ffi::c_ushort,
            high: 0x50f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x531 as std::ffi::c_ushort,
            high: 0x556 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x559 as std::ffi::c_ushort,
            high: 0x559 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x561 as std::ffi::c_ushort,
            high: 0x587 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5d0 as std::ffi::c_ushort,
            high: 0x5ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5f0 as std::ffi::c_ushort,
            high: 0x5f2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x621 as std::ffi::c_ushort,
            high: 0x63a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x640 as std::ffi::c_ushort,
            high: 0x64a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x66e as std::ffi::c_ushort,
            high: 0x66f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x671 as std::ffi::c_ushort,
            high: 0x6d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d5 as std::ffi::c_ushort,
            high: 0x6d5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e5 as std::ffi::c_ushort,
            high: 0x6e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ee as std::ffi::c_ushort,
            high: 0x6ef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6fa as std::ffi::c_ushort,
            high: 0x6fc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ff as std::ffi::c_ushort,
            high: 0x6ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x710 as std::ffi::c_ushort,
            high: 0x710 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x712 as std::ffi::c_ushort,
            high: 0x72f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x74d as std::ffi::c_ushort,
            high: 0x74f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x780 as std::ffi::c_ushort,
            high: 0x7a5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7b1 as std::ffi::c_ushort,
            high: 0x7b1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x904 as std::ffi::c_ushort,
            high: 0x939 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93d as std::ffi::c_ushort,
            high: 0x93d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x950 as std::ffi::c_ushort,
            high: 0x950 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x958 as std::ffi::c_ushort,
            high: 0x961 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x985 as std::ffi::c_ushort,
            high: 0x98c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x98f as std::ffi::c_ushort,
            high: 0x990 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x993 as std::ffi::c_ushort,
            high: 0x9a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9aa as std::ffi::c_ushort,
            high: 0x9b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9b2 as std::ffi::c_ushort,
            high: 0x9b2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9b6 as std::ffi::c_ushort,
            high: 0x9b9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9bd as std::ffi::c_ushort,
            high: 0x9bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9dc as std::ffi::c_ushort,
            high: 0x9dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9df as std::ffi::c_ushort,
            high: 0x9e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f0 as std::ffi::c_ushort,
            high: 0x9f1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa05 as std::ffi::c_ushort,
            high: 0xa0a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa0f as std::ffi::c_ushort,
            high: 0xa10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa13 as std::ffi::c_ushort,
            high: 0xa28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa2a as std::ffi::c_ushort,
            high: 0xa30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa32 as std::ffi::c_ushort,
            high: 0xa33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa35 as std::ffi::c_ushort,
            high: 0xa36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa38 as std::ffi::c_ushort,
            high: 0xa39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa59 as std::ffi::c_ushort,
            high: 0xa5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa5e as std::ffi::c_ushort,
            high: 0xa5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa72 as std::ffi::c_ushort,
            high: 0xa74 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa85 as std::ffi::c_ushort,
            high: 0xa8d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa8f as std::ffi::c_ushort,
            high: 0xa91 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa93 as std::ffi::c_ushort,
            high: 0xaa8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaaa as std::ffi::c_ushort,
            high: 0xab0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xab2 as std::ffi::c_ushort,
            high: 0xab3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xab5 as std::ffi::c_ushort,
            high: 0xab9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabd as std::ffi::c_ushort,
            high: 0xabd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xad0 as std::ffi::c_ushort,
            high: 0xad0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae0 as std::ffi::c_ushort,
            high: 0xae1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb05 as std::ffi::c_ushort,
            high: 0xb0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb0f as std::ffi::c_ushort,
            high: 0xb10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb13 as std::ffi::c_ushort,
            high: 0xb28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb2a as std::ffi::c_ushort,
            high: 0xb30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb32 as std::ffi::c_ushort,
            high: 0xb33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb35 as std::ffi::c_ushort,
            high: 0xb39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3d as std::ffi::c_ushort,
            high: 0xb3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5c as std::ffi::c_ushort,
            high: 0xb5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5f as std::ffi::c_ushort,
            high: 0xb61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb71 as std::ffi::c_ushort,
            high: 0xb71 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb83 as std::ffi::c_ushort,
            high: 0xb83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb85 as std::ffi::c_ushort,
            high: 0xb8a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb8e as std::ffi::c_ushort,
            high: 0xb90 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb92 as std::ffi::c_ushort,
            high: 0xb95 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb99 as std::ffi::c_ushort,
            high: 0xb9a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9c as std::ffi::c_ushort,
            high: 0xb9c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9e as std::ffi::c_ushort,
            high: 0xb9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba3 as std::ffi::c_ushort,
            high: 0xba4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba8 as std::ffi::c_ushort,
            high: 0xbaa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbae as std::ffi::c_ushort,
            high: 0xbb5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbb7 as std::ffi::c_ushort,
            high: 0xbb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc05 as std::ffi::c_ushort,
            high: 0xc0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc0e as std::ffi::c_ushort,
            high: 0xc10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc12 as std::ffi::c_ushort,
            high: 0xc28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc2a as std::ffi::c_ushort,
            high: 0xc33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc35 as std::ffi::c_ushort,
            high: 0xc39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc60 as std::ffi::c_ushort,
            high: 0xc61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc85 as std::ffi::c_ushort,
            high: 0xc8c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc8e as std::ffi::c_ushort,
            high: 0xc90 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc92 as std::ffi::c_ushort,
            high: 0xca8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcaa as std::ffi::c_ushort,
            high: 0xcb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcb5 as std::ffi::c_ushort,
            high: 0xcb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbd as std::ffi::c_ushort,
            high: 0xcbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcde as std::ffi::c_ushort,
            high: 0xcde as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xce0 as std::ffi::c_ushort,
            high: 0xce1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd05 as std::ffi::c_ushort,
            high: 0xd0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd0e as std::ffi::c_ushort,
            high: 0xd10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd12 as std::ffi::c_ushort,
            high: 0xd28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd2a as std::ffi::c_ushort,
            high: 0xd39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd60 as std::ffi::c_ushort,
            high: 0xd61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd85 as std::ffi::c_ushort,
            high: 0xd96 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd9a as std::ffi::c_ushort,
            high: 0xdb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdb3 as std::ffi::c_ushort,
            high: 0xdbb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdbd as std::ffi::c_ushort,
            high: 0xdbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdc0 as std::ffi::c_ushort,
            high: 0xdc6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe01 as std::ffi::c_ushort,
            high: 0xe30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe32 as std::ffi::c_ushort,
            high: 0xe33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe40 as std::ffi::c_ushort,
            high: 0xe46 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe81 as std::ffi::c_ushort,
            high: 0xe82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe84 as std::ffi::c_ushort,
            high: 0xe84 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe87 as std::ffi::c_ushort,
            high: 0xe88 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe8a as std::ffi::c_ushort,
            high: 0xe8a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe8d as std::ffi::c_ushort,
            high: 0xe8d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe94 as std::ffi::c_ushort,
            high: 0xe97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe99 as std::ffi::c_ushort,
            high: 0xe9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea1 as std::ffi::c_ushort,
            high: 0xea3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea5 as std::ffi::c_ushort,
            high: 0xea5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea7 as std::ffi::c_ushort,
            high: 0xea7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeaa as std::ffi::c_ushort,
            high: 0xeab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xead as std::ffi::c_ushort,
            high: 0xeb0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb2 as std::ffi::c_ushort,
            high: 0xeb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xebd as std::ffi::c_ushort,
            high: 0xebd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec0 as std::ffi::c_ushort,
            high: 0xec4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec6 as std::ffi::c_ushort,
            high: 0xec6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xedc as std::ffi::c_ushort,
            high: 0xedd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf00 as std::ffi::c_ushort,
            high: 0xf00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf40 as std::ffi::c_ushort,
            high: 0xf47 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf49 as std::ffi::c_ushort,
            high: 0xf6a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf88 as std::ffi::c_ushort,
            high: 0xf8b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1000 as std::ffi::c_ushort,
            high: 0x1021 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1023 as std::ffi::c_ushort,
            high: 0x1027 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1029 as std::ffi::c_ushort,
            high: 0x102a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1050 as std::ffi::c_ushort,
            high: 0x1055 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10a0 as std::ffi::c_ushort,
            high: 0x10c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10d0 as std::ffi::c_ushort,
            high: 0x10f8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1100 as std::ffi::c_ushort,
            high: 0x1159 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x115f as std::ffi::c_ushort,
            high: 0x11a2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11a8 as std::ffi::c_ushort,
            high: 0x11f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1200 as std::ffi::c_ushort,
            high: 0x1206 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1208 as std::ffi::c_ushort,
            high: 0x1246 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1248 as std::ffi::c_ushort,
            high: 0x1248 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x124a as std::ffi::c_ushort,
            high: 0x124d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1250 as std::ffi::c_ushort,
            high: 0x1256 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1258 as std::ffi::c_ushort,
            high: 0x1258 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x125a as std::ffi::c_ushort,
            high: 0x125d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1260 as std::ffi::c_ushort,
            high: 0x1286 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1288 as std::ffi::c_ushort,
            high: 0x1288 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x128a as std::ffi::c_ushort,
            high: 0x128d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1290 as std::ffi::c_ushort,
            high: 0x12ae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b0 as std::ffi::c_ushort,
            high: 0x12b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b2 as std::ffi::c_ushort,
            high: 0x12b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b8 as std::ffi::c_ushort,
            high: 0x12be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c0 as std::ffi::c_ushort,
            high: 0x12c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c2 as std::ffi::c_ushort,
            high: 0x12c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c8 as std::ffi::c_ushort,
            high: 0x12ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12d0 as std::ffi::c_ushort,
            high: 0x12d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12d8 as std::ffi::c_ushort,
            high: 0x12ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12f0 as std::ffi::c_ushort,
            high: 0x130e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1310 as std::ffi::c_ushort,
            high: 0x1310 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1312 as std::ffi::c_ushort,
            high: 0x1315 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1318 as std::ffi::c_ushort,
            high: 0x131e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1320 as std::ffi::c_ushort,
            high: 0x1346 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1348 as std::ffi::c_ushort,
            high: 0x135a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13a0 as std::ffi::c_ushort,
            high: 0x13f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1401 as std::ffi::c_ushort,
            high: 0x166c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x166f as std::ffi::c_ushort,
            high: 0x1676 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1681 as std::ffi::c_ushort,
            high: 0x169a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16a0 as std::ffi::c_ushort,
            high: 0x16ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1700 as std::ffi::c_ushort,
            high: 0x170c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x170e as std::ffi::c_ushort,
            high: 0x1711 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1720 as std::ffi::c_ushort,
            high: 0x1731 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1740 as std::ffi::c_ushort,
            high: 0x1751 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1760 as std::ffi::c_ushort,
            high: 0x176c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x176e as std::ffi::c_ushort,
            high: 0x1770 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1780 as std::ffi::c_ushort,
            high: 0x17b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d7 as std::ffi::c_ushort,
            high: 0x17d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17dc as std::ffi::c_ushort,
            high: 0x17dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1820 as std::ffi::c_ushort,
            high: 0x1877 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1880 as std::ffi::c_ushort,
            high: 0x18a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1900 as std::ffi::c_ushort,
            high: 0x191c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1950 as std::ffi::c_ushort,
            high: 0x196d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1970 as std::ffi::c_ushort,
            high: 0x1974 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d00 as std::ffi::c_ushort,
            high: 0x1d6b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e00 as std::ffi::c_ushort,
            high: 0x1e9b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea0 as std::ffi::c_ushort,
            high: 0x1ef9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f00 as std::ffi::c_ushort,
            high: 0x1f15 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f18 as std::ffi::c_ushort,
            high: 0x1f1d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f20 as std::ffi::c_ushort,
            high: 0x1f45 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f48 as std::ffi::c_ushort,
            high: 0x1f4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f50 as std::ffi::c_ushort,
            high: 0x1f57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f59 as std::ffi::c_ushort,
            high: 0x1f59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5b as std::ffi::c_ushort,
            high: 0x1f5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5d as std::ffi::c_ushort,
            high: 0x1f5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5f as std::ffi::c_ushort,
            high: 0x1f7d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f80 as std::ffi::c_ushort,
            high: 0x1fb4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fb6 as std::ffi::c_ushort,
            high: 0x1fbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbe as std::ffi::c_ushort,
            high: 0x1fbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc2 as std::ffi::c_ushort,
            high: 0x1fc4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc6 as std::ffi::c_ushort,
            high: 0x1fcc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd0 as std::ffi::c_ushort,
            high: 0x1fd3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd6 as std::ffi::c_ushort,
            high: 0x1fdb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fe0 as std::ffi::c_ushort,
            high: 0x1fec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff2 as std::ffi::c_ushort,
            high: 0x1ff4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff6 as std::ffi::c_ushort,
            high: 0x1ffc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2071 as std::ffi::c_ushort,
            high: 0x2071 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207f as std::ffi::c_ushort,
            high: 0x207f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2102 as std::ffi::c_ushort,
            high: 0x2102 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2107 as std::ffi::c_ushort,
            high: 0x2107 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x210a as std::ffi::c_ushort,
            high: 0x2113 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2115 as std::ffi::c_ushort,
            high: 0x2115 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2119 as std::ffi::c_ushort,
            high: 0x211d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2124 as std::ffi::c_ushort,
            high: 0x2124 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2126 as std::ffi::c_ushort,
            high: 0x2126 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2128 as std::ffi::c_ushort,
            high: 0x2128 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212a as std::ffi::c_ushort,
            high: 0x212d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212f as std::ffi::c_ushort,
            high: 0x2131 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2133 as std::ffi::c_ushort,
            high: 0x2139 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213d as std::ffi::c_ushort,
            high: 0x213f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2145 as std::ffi::c_ushort,
            high: 0x2149 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3005 as std::ffi::c_ushort,
            high: 0x3006 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3031 as std::ffi::c_ushort,
            high: 0x3035 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303b as std::ffi::c_ushort,
            high: 0x303c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3041 as std::ffi::c_ushort,
            high: 0x3096 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309d as std::ffi::c_ushort,
            high: 0x309f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30a1 as std::ffi::c_ushort,
            high: 0x30fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30fc as std::ffi::c_ushort,
            high: 0x30ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3105 as std::ffi::c_ushort,
            high: 0x312c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3131 as std::ffi::c_ushort,
            high: 0x318e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x31a0 as std::ffi::c_ushort,
            high: 0x31b7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x31f0 as std::ffi::c_ushort,
            high: 0x31ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3400 as std::ffi::c_ushort,
            high: 0x3400 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4db5 as std::ffi::c_ushort,
            high: 0x4db5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e00 as std::ffi::c_ushort,
            high: 0x4e00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9fa5 as std::ffi::c_ushort,
            high: 0x9fa5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa000 as std::ffi::c_ushort,
            high: 0xa48c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac00 as std::ffi::c_ushort,
            high: 0xac00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd7a3 as std::ffi::c_ushort,
            high: 0xd7a3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf900 as std::ffi::c_ushort,
            high: 0xfa2d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfa30 as std::ffi::c_ushort,
            high: 0xfa6a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb00 as std::ffi::c_ushort,
            high: 0xfb06 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb13 as std::ffi::c_ushort,
            high: 0xfb17 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1d as std::ffi::c_ushort,
            high: 0xfb1d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1f as std::ffi::c_ushort,
            high: 0xfb28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb2a as std::ffi::c_ushort,
            high: 0xfb36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb38 as std::ffi::c_ushort,
            high: 0xfb3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb3e as std::ffi::c_ushort,
            high: 0xfb3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb40 as std::ffi::c_ushort,
            high: 0xfb41 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb43 as std::ffi::c_ushort,
            high: 0xfb44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb46 as std::ffi::c_ushort,
            high: 0xfbb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfbd3 as std::ffi::c_ushort,
            high: 0xfd3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd50 as std::ffi::c_ushort,
            high: 0xfd8f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd92 as std::ffi::c_ushort,
            high: 0xfdc7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfdf0 as std::ffi::c_ushort,
            high: 0xfdfb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe70 as std::ffi::c_ushort,
            high: 0xfe74 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe76 as std::ffi::c_ushort,
            high: 0xfefc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff21 as std::ffi::c_ushort,
            high: 0xff3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff41 as std::ffi::c_ushort,
            high: 0xff5a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff66 as std::ffi::c_ushort,
            high: 0xffbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffc2 as std::ffi::c_ushort,
            high: 0xffc7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffca as std::ffi::c_ushort,
            high: 0xffcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffd2 as std::ffi::c_ushort,
            high: 0xffd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffda as std::ffi::c_ushort,
            high: 0xffdc as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "295:26"]
static mut xmlLL: [xmlChLRange; 50] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10000 as std::ffi::c_uint,
            high: 0x1000b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1000d as std::ffi::c_uint,
            high: 0x10026 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10028 as std::ffi::c_uint,
            high: 0x1003a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1003c as std::ffi::c_uint,
            high: 0x1003d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1003f as std::ffi::c_uint,
            high: 0x1004d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10050 as std::ffi::c_uint,
            high: 0x1005d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10080 as std::ffi::c_uint,
            high: 0x100fa as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10300 as std::ffi::c_uint,
            high: 0x1031e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10330 as std::ffi::c_uint,
            high: 0x10349 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10380 as std::ffi::c_uint,
            high: 0x1039d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10400 as std::ffi::c_uint,
            high: 0x1049d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10800 as std::ffi::c_uint,
            high: 0x10805 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10808 as std::ffi::c_uint,
            high: 0x10808 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1080a as std::ffi::c_uint,
            high: 0x10835 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10837 as std::ffi::c_uint,
            high: 0x10838 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1083c as std::ffi::c_uint,
            high: 0x1083c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1083f as std::ffi::c_uint,
            high: 0x1083f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d400 as std::ffi::c_uint,
            high: 0x1d454 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d456 as std::ffi::c_uint,
            high: 0x1d49c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d49e as std::ffi::c_uint,
            high: 0x1d49f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a2 as std::ffi::c_uint,
            high: 0x1d4a2 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a5 as std::ffi::c_uint,
            high: 0x1d4a6 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a9 as std::ffi::c_uint,
            high: 0x1d4ac as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4ae as std::ffi::c_uint,
            high: 0x1d4b9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4bb as std::ffi::c_uint,
            high: 0x1d4bb as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4bd as std::ffi::c_uint,
            high: 0x1d4c3 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4c5 as std::ffi::c_uint,
            high: 0x1d505 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d507 as std::ffi::c_uint,
            high: 0x1d50a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d50d as std::ffi::c_uint,
            high: 0x1d514 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d516 as std::ffi::c_uint,
            high: 0x1d51c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d51e as std::ffi::c_uint,
            high: 0x1d539 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d53b as std::ffi::c_uint,
            high: 0x1d53e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d540 as std::ffi::c_uint,
            high: 0x1d544 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d546 as std::ffi::c_uint,
            high: 0x1d546 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d54a as std::ffi::c_uint,
            high: 0x1d550 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d552 as std::ffi::c_uint,
            high: 0x1d6a3 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6a8 as std::ffi::c_uint,
            high: 0x1d6c0 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6c2 as std::ffi::c_uint,
            high: 0x1d6da as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6dc as std::ffi::c_uint,
            high: 0x1d6fa as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6fc as std::ffi::c_uint,
            high: 0x1d714 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d716 as std::ffi::c_uint,
            high: 0x1d734 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d736 as std::ffi::c_uint,
            high: 0x1d74e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d750 as std::ffi::c_uint,
            high: 0x1d76e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d770 as std::ffi::c_uint,
            high: 0x1d788 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d78a as std::ffi::c_uint,
            high: 0x1d7a8 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7aa as std::ffi::c_uint,
            high: 0x1d7c2 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7c4 as std::ffi::c_uint,
            high: 0x1d7c9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x20000 as std::ffi::c_uint,
            high: 0x20000 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x2a6d6 as std::ffi::c_uint,
            high: 0x2a6d6 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x2f800 as std::ffi::c_uint,
            high: 0x2fa1d as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "312:24"]
static mut xmlLG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 279 as std::ffi::c_int,
            nbLongRange: 50 as std::ffi::c_int,
            shortRange: xmlLS.as_ptr(),
            longRange: xmlLL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "314:26"]
static mut xmlLlS: [xmlChSRange; 396] = [
    {
        let mut init = _xmlChSRange {
            low: 0x61 as std::ffi::c_ushort,
            high: 0x7a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaa as std::ffi::c_ushort,
            high: 0xaa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5 as std::ffi::c_ushort,
            high: 0xb5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba as std::ffi::c_ushort,
            high: 0xba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdf as std::ffi::c_ushort,
            high: 0xf6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf8 as std::ffi::c_ushort,
            high: 0xff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x101 as std::ffi::c_ushort,
            high: 0x101 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x103 as std::ffi::c_ushort,
            high: 0x103 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x105 as std::ffi::c_ushort,
            high: 0x105 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x107 as std::ffi::c_ushort,
            high: 0x107 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x109 as std::ffi::c_ushort,
            high: 0x109 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10b as std::ffi::c_ushort,
            high: 0x10b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10d as std::ffi::c_ushort,
            high: 0x10d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10f as std::ffi::c_ushort,
            high: 0x10f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x111 as std::ffi::c_ushort,
            high: 0x111 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x113 as std::ffi::c_ushort,
            high: 0x113 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x115 as std::ffi::c_ushort,
            high: 0x115 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x117 as std::ffi::c_ushort,
            high: 0x117 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x119 as std::ffi::c_ushort,
            high: 0x119 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11b as std::ffi::c_ushort,
            high: 0x11b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11d as std::ffi::c_ushort,
            high: 0x11d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11f as std::ffi::c_ushort,
            high: 0x11f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x121 as std::ffi::c_ushort,
            high: 0x121 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x123 as std::ffi::c_ushort,
            high: 0x123 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x125 as std::ffi::c_ushort,
            high: 0x125 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x127 as std::ffi::c_ushort,
            high: 0x127 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x129 as std::ffi::c_ushort,
            high: 0x129 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b as std::ffi::c_ushort,
            high: 0x12b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12d as std::ffi::c_ushort,
            high: 0x12d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12f as std::ffi::c_ushort,
            high: 0x12f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x131 as std::ffi::c_ushort,
            high: 0x131 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x133 as std::ffi::c_ushort,
            high: 0x133 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x135 as std::ffi::c_ushort,
            high: 0x135 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x137 as std::ffi::c_ushort,
            high: 0x138 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13a as std::ffi::c_ushort,
            high: 0x13a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13c as std::ffi::c_ushort,
            high: 0x13c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13e as std::ffi::c_ushort,
            high: 0x13e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x140 as std::ffi::c_ushort,
            high: 0x140 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x142 as std::ffi::c_ushort,
            high: 0x142 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x144 as std::ffi::c_ushort,
            high: 0x144 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x146 as std::ffi::c_ushort,
            high: 0x146 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x148 as std::ffi::c_ushort,
            high: 0x149 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14b as std::ffi::c_ushort,
            high: 0x14b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14d as std::ffi::c_ushort,
            high: 0x14d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14f as std::ffi::c_ushort,
            high: 0x14f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x151 as std::ffi::c_ushort,
            high: 0x151 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x153 as std::ffi::c_ushort,
            high: 0x153 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x155 as std::ffi::c_ushort,
            high: 0x155 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x157 as std::ffi::c_ushort,
            high: 0x157 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x159 as std::ffi::c_ushort,
            high: 0x159 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15b as std::ffi::c_ushort,
            high: 0x15b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15d as std::ffi::c_ushort,
            high: 0x15d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15f as std::ffi::c_ushort,
            high: 0x15f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x161 as std::ffi::c_ushort,
            high: 0x161 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x163 as std::ffi::c_ushort,
            high: 0x163 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x165 as std::ffi::c_ushort,
            high: 0x165 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x167 as std::ffi::c_ushort,
            high: 0x167 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x169 as std::ffi::c_ushort,
            high: 0x169 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16b as std::ffi::c_ushort,
            high: 0x16b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16d as std::ffi::c_ushort,
            high: 0x16d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16f as std::ffi::c_ushort,
            high: 0x16f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x171 as std::ffi::c_ushort,
            high: 0x171 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x173 as std::ffi::c_ushort,
            high: 0x173 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x175 as std::ffi::c_ushort,
            high: 0x175 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x177 as std::ffi::c_ushort,
            high: 0x177 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17a as std::ffi::c_ushort,
            high: 0x17a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17c as std::ffi::c_ushort,
            high: 0x17c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17e as std::ffi::c_ushort,
            high: 0x180 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x183 as std::ffi::c_ushort,
            high: 0x183 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x185 as std::ffi::c_ushort,
            high: 0x185 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x188 as std::ffi::c_ushort,
            high: 0x188 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x18c as std::ffi::c_ushort,
            high: 0x18d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x192 as std::ffi::c_ushort,
            high: 0x192 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x195 as std::ffi::c_ushort,
            high: 0x195 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x199 as std::ffi::c_ushort,
            high: 0x19b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x19e as std::ffi::c_ushort,
            high: 0x19e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a1 as std::ffi::c_ushort,
            high: 0x1a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a3 as std::ffi::c_ushort,
            high: 0x1a3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a5 as std::ffi::c_ushort,
            high: 0x1a5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a8 as std::ffi::c_ushort,
            high: 0x1a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1aa as std::ffi::c_ushort,
            high: 0x1ab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ad as std::ffi::c_ushort,
            high: 0x1ad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b0 as std::ffi::c_ushort,
            high: 0x1b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b4 as std::ffi::c_ushort,
            high: 0x1b4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b6 as std::ffi::c_ushort,
            high: 0x1b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b9 as std::ffi::c_ushort,
            high: 0x1ba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1bd as std::ffi::c_ushort,
            high: 0x1bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c6 as std::ffi::c_ushort,
            high: 0x1c6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c9 as std::ffi::c_ushort,
            high: 0x1c9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1cc as std::ffi::c_ushort,
            high: 0x1cc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ce as std::ffi::c_ushort,
            high: 0x1ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d0 as std::ffi::c_ushort,
            high: 0x1d0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d2 as std::ffi::c_ushort,
            high: 0x1d2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d4 as std::ffi::c_ushort,
            high: 0x1d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d6 as std::ffi::c_ushort,
            high: 0x1d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d8 as std::ffi::c_ushort,
            high: 0x1d8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1da as std::ffi::c_ushort,
            high: 0x1da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1dc as std::ffi::c_ushort,
            high: 0x1dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1df as std::ffi::c_ushort,
            high: 0x1df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1 as std::ffi::c_ushort,
            high: 0x1e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3 as std::ffi::c_ushort,
            high: 0x1e3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5 as std::ffi::c_ushort,
            high: 0x1e5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7 as std::ffi::c_ushort,
            high: 0x1e7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e9 as std::ffi::c_ushort,
            high: 0x1e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb as std::ffi::c_ushort,
            high: 0x1eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed as std::ffi::c_ushort,
            high: 0x1ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef as std::ffi::c_ushort,
            high: 0x1f0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f3 as std::ffi::c_ushort,
            high: 0x1f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5 as std::ffi::c_ushort,
            high: 0x1f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f9 as std::ffi::c_ushort,
            high: 0x1f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fb as std::ffi::c_ushort,
            high: 0x1fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd as std::ffi::c_ushort,
            high: 0x1fd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff as std::ffi::c_ushort,
            high: 0x1ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x201 as std::ffi::c_ushort,
            high: 0x201 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x203 as std::ffi::c_ushort,
            high: 0x203 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x205 as std::ffi::c_ushort,
            high: 0x205 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207 as std::ffi::c_ushort,
            high: 0x207 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x209 as std::ffi::c_ushort,
            high: 0x209 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20b as std::ffi::c_ushort,
            high: 0x20b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20d as std::ffi::c_ushort,
            high: 0x20d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20f as std::ffi::c_ushort,
            high: 0x20f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x211 as std::ffi::c_ushort,
            high: 0x211 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213 as std::ffi::c_ushort,
            high: 0x213 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x215 as std::ffi::c_ushort,
            high: 0x215 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x217 as std::ffi::c_ushort,
            high: 0x217 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x219 as std::ffi::c_ushort,
            high: 0x219 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21b as std::ffi::c_ushort,
            high: 0x21b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d as std::ffi::c_ushort,
            high: 0x21d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21f as std::ffi::c_ushort,
            high: 0x21f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x221 as std::ffi::c_ushort,
            high: 0x221 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x223 as std::ffi::c_ushort,
            high: 0x223 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x225 as std::ffi::c_ushort,
            high: 0x225 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x227 as std::ffi::c_ushort,
            high: 0x227 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x229 as std::ffi::c_ushort,
            high: 0x229 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22b as std::ffi::c_ushort,
            high: 0x22b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22d as std::ffi::c_ushort,
            high: 0x22d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22f as std::ffi::c_ushort,
            high: 0x22f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x231 as std::ffi::c_ushort,
            high: 0x231 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x233 as std::ffi::c_ushort,
            high: 0x236 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x250 as std::ffi::c_ushort,
            high: 0x2af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x390 as std::ffi::c_ushort,
            high: 0x390 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ac as std::ffi::c_ushort,
            high: 0x3ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d0 as std::ffi::c_ushort,
            high: 0x3d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d5 as std::ffi::c_ushort,
            high: 0x3d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d9 as std::ffi::c_ushort,
            high: 0x3d9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3db as std::ffi::c_ushort,
            high: 0x3db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3dd as std::ffi::c_ushort,
            high: 0x3dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3df as std::ffi::c_ushort,
            high: 0x3df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e1 as std::ffi::c_ushort,
            high: 0x3e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e3 as std::ffi::c_ushort,
            high: 0x3e3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e5 as std::ffi::c_ushort,
            high: 0x3e5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e7 as std::ffi::c_ushort,
            high: 0x3e7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e9 as std::ffi::c_ushort,
            high: 0x3e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3eb as std::ffi::c_ushort,
            high: 0x3eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ed as std::ffi::c_ushort,
            high: 0x3ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ef as std::ffi::c_ushort,
            high: 0x3f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f5 as std::ffi::c_ushort,
            high: 0x3f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f8 as std::ffi::c_ushort,
            high: 0x3f8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3fb as std::ffi::c_ushort,
            high: 0x3fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x430 as std::ffi::c_ushort,
            high: 0x45f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x461 as std::ffi::c_ushort,
            high: 0x461 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x463 as std::ffi::c_ushort,
            high: 0x463 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x465 as std::ffi::c_ushort,
            high: 0x465 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x467 as std::ffi::c_ushort,
            high: 0x467 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x469 as std::ffi::c_ushort,
            high: 0x469 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46b as std::ffi::c_ushort,
            high: 0x46b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46d as std::ffi::c_ushort,
            high: 0x46d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46f as std::ffi::c_ushort,
            high: 0x46f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x471 as std::ffi::c_ushort,
            high: 0x471 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x473 as std::ffi::c_ushort,
            high: 0x473 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x475 as std::ffi::c_ushort,
            high: 0x475 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x477 as std::ffi::c_ushort,
            high: 0x477 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x479 as std::ffi::c_ushort,
            high: 0x479 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47b as std::ffi::c_ushort,
            high: 0x47b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47d as std::ffi::c_ushort,
            high: 0x47d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47f as std::ffi::c_ushort,
            high: 0x47f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x481 as std::ffi::c_ushort,
            high: 0x481 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48b as std::ffi::c_ushort,
            high: 0x48b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48d as std::ffi::c_ushort,
            high: 0x48d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48f as std::ffi::c_ushort,
            high: 0x48f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x491 as std::ffi::c_ushort,
            high: 0x491 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x493 as std::ffi::c_ushort,
            high: 0x493 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x495 as std::ffi::c_ushort,
            high: 0x495 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x497 as std::ffi::c_ushort,
            high: 0x497 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x499 as std::ffi::c_ushort,
            high: 0x499 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49b as std::ffi::c_ushort,
            high: 0x49b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49d as std::ffi::c_ushort,
            high: 0x49d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49f as std::ffi::c_ushort,
            high: 0x49f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a1 as std::ffi::c_ushort,
            high: 0x4a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a3 as std::ffi::c_ushort,
            high: 0x4a3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a5 as std::ffi::c_ushort,
            high: 0x4a5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a7 as std::ffi::c_ushort,
            high: 0x4a7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a9 as std::ffi::c_ushort,
            high: 0x4a9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ab as std::ffi::c_ushort,
            high: 0x4ab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ad as std::ffi::c_ushort,
            high: 0x4ad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4af as std::ffi::c_ushort,
            high: 0x4af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b1 as std::ffi::c_ushort,
            high: 0x4b1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b3 as std::ffi::c_ushort,
            high: 0x4b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b5 as std::ffi::c_ushort,
            high: 0x4b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b7 as std::ffi::c_ushort,
            high: 0x4b7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b9 as std::ffi::c_ushort,
            high: 0x4b9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4bb as std::ffi::c_ushort,
            high: 0x4bb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4bd as std::ffi::c_ushort,
            high: 0x4bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4bf as std::ffi::c_ushort,
            high: 0x4bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c2 as std::ffi::c_ushort,
            high: 0x4c2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c4 as std::ffi::c_ushort,
            high: 0x4c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c6 as std::ffi::c_ushort,
            high: 0x4c6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c8 as std::ffi::c_ushort,
            high: 0x4c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ca as std::ffi::c_ushort,
            high: 0x4ca as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4cc as std::ffi::c_ushort,
            high: 0x4cc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ce as std::ffi::c_ushort,
            high: 0x4ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d1 as std::ffi::c_ushort,
            high: 0x4d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d3 as std::ffi::c_ushort,
            high: 0x4d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d5 as std::ffi::c_ushort,
            high: 0x4d5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d7 as std::ffi::c_ushort,
            high: 0x4d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d9 as std::ffi::c_ushort,
            high: 0x4d9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4db as std::ffi::c_ushort,
            high: 0x4db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4dd as std::ffi::c_ushort,
            high: 0x4dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4df as std::ffi::c_ushort,
            high: 0x4df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e1 as std::ffi::c_ushort,
            high: 0x4e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e3 as std::ffi::c_ushort,
            high: 0x4e3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e5 as std::ffi::c_ushort,
            high: 0x4e5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e7 as std::ffi::c_ushort,
            high: 0x4e7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e9 as std::ffi::c_ushort,
            high: 0x4e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4eb as std::ffi::c_ushort,
            high: 0x4eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ed as std::ffi::c_ushort,
            high: 0x4ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ef as std::ffi::c_ushort,
            high: 0x4ef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f1 as std::ffi::c_ushort,
            high: 0x4f1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f3 as std::ffi::c_ushort,
            high: 0x4f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f5 as std::ffi::c_ushort,
            high: 0x4f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f9 as std::ffi::c_ushort,
            high: 0x4f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x501 as std::ffi::c_ushort,
            high: 0x501 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x503 as std::ffi::c_ushort,
            high: 0x503 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x505 as std::ffi::c_ushort,
            high: 0x505 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x507 as std::ffi::c_ushort,
            high: 0x507 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x509 as std::ffi::c_ushort,
            high: 0x509 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50b as std::ffi::c_ushort,
            high: 0x50b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50d as std::ffi::c_ushort,
            high: 0x50d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50f as std::ffi::c_ushort,
            high: 0x50f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x561 as std::ffi::c_ushort,
            high: 0x587 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d00 as std::ffi::c_ushort,
            high: 0x1d2b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d62 as std::ffi::c_ushort,
            high: 0x1d6b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e01 as std::ffi::c_ushort,
            high: 0x1e01 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e03 as std::ffi::c_ushort,
            high: 0x1e03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e05 as std::ffi::c_ushort,
            high: 0x1e05 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e07 as std::ffi::c_ushort,
            high: 0x1e07 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e09 as std::ffi::c_ushort,
            high: 0x1e09 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0b as std::ffi::c_ushort,
            high: 0x1e0b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0d as std::ffi::c_ushort,
            high: 0x1e0d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0f as std::ffi::c_ushort,
            high: 0x1e0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e11 as std::ffi::c_ushort,
            high: 0x1e11 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e13 as std::ffi::c_ushort,
            high: 0x1e13 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e15 as std::ffi::c_ushort,
            high: 0x1e15 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e17 as std::ffi::c_ushort,
            high: 0x1e17 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e19 as std::ffi::c_ushort,
            high: 0x1e19 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1b as std::ffi::c_ushort,
            high: 0x1e1b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1d as std::ffi::c_ushort,
            high: 0x1e1d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1f as std::ffi::c_ushort,
            high: 0x1e1f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e21 as std::ffi::c_ushort,
            high: 0x1e21 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e23 as std::ffi::c_ushort,
            high: 0x1e23 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e25 as std::ffi::c_ushort,
            high: 0x1e25 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e27 as std::ffi::c_ushort,
            high: 0x1e27 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e29 as std::ffi::c_ushort,
            high: 0x1e29 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2b as std::ffi::c_ushort,
            high: 0x1e2b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2d as std::ffi::c_ushort,
            high: 0x1e2d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2f as std::ffi::c_ushort,
            high: 0x1e2f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e31 as std::ffi::c_ushort,
            high: 0x1e31 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e33 as std::ffi::c_ushort,
            high: 0x1e33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e35 as std::ffi::c_ushort,
            high: 0x1e35 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e37 as std::ffi::c_ushort,
            high: 0x1e37 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e39 as std::ffi::c_ushort,
            high: 0x1e39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3b as std::ffi::c_ushort,
            high: 0x1e3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3d as std::ffi::c_ushort,
            high: 0x1e3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3f as std::ffi::c_ushort,
            high: 0x1e3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e41 as std::ffi::c_ushort,
            high: 0x1e41 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e43 as std::ffi::c_ushort,
            high: 0x1e43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e45 as std::ffi::c_ushort,
            high: 0x1e45 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e47 as std::ffi::c_ushort,
            high: 0x1e47 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e49 as std::ffi::c_ushort,
            high: 0x1e49 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4b as std::ffi::c_ushort,
            high: 0x1e4b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4d as std::ffi::c_ushort,
            high: 0x1e4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4f as std::ffi::c_ushort,
            high: 0x1e4f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e51 as std::ffi::c_ushort,
            high: 0x1e51 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e53 as std::ffi::c_ushort,
            high: 0x1e53 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e55 as std::ffi::c_ushort,
            high: 0x1e55 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e57 as std::ffi::c_ushort,
            high: 0x1e57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e59 as std::ffi::c_ushort,
            high: 0x1e59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5b as std::ffi::c_ushort,
            high: 0x1e5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5d as std::ffi::c_ushort,
            high: 0x1e5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5f as std::ffi::c_ushort,
            high: 0x1e5f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e61 as std::ffi::c_ushort,
            high: 0x1e61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e63 as std::ffi::c_ushort,
            high: 0x1e63 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e65 as std::ffi::c_ushort,
            high: 0x1e65 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e67 as std::ffi::c_ushort,
            high: 0x1e67 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e69 as std::ffi::c_ushort,
            high: 0x1e69 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6b as std::ffi::c_ushort,
            high: 0x1e6b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6d as std::ffi::c_ushort,
            high: 0x1e6d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6f as std::ffi::c_ushort,
            high: 0x1e6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e71 as std::ffi::c_ushort,
            high: 0x1e71 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e73 as std::ffi::c_ushort,
            high: 0x1e73 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e75 as std::ffi::c_ushort,
            high: 0x1e75 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e77 as std::ffi::c_ushort,
            high: 0x1e77 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e79 as std::ffi::c_ushort,
            high: 0x1e79 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7b as std::ffi::c_ushort,
            high: 0x1e7b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7d as std::ffi::c_ushort,
            high: 0x1e7d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7f as std::ffi::c_ushort,
            high: 0x1e7f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e81 as std::ffi::c_ushort,
            high: 0x1e81 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e83 as std::ffi::c_ushort,
            high: 0x1e83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e85 as std::ffi::c_ushort,
            high: 0x1e85 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e87 as std::ffi::c_ushort,
            high: 0x1e87 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e89 as std::ffi::c_ushort,
            high: 0x1e89 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8b as std::ffi::c_ushort,
            high: 0x1e8b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8d as std::ffi::c_ushort,
            high: 0x1e8d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8f as std::ffi::c_ushort,
            high: 0x1e8f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e91 as std::ffi::c_ushort,
            high: 0x1e91 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e93 as std::ffi::c_ushort,
            high: 0x1e93 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e95 as std::ffi::c_ushort,
            high: 0x1e9b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea1 as std::ffi::c_ushort,
            high: 0x1ea1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea3 as std::ffi::c_ushort,
            high: 0x1ea3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea5 as std::ffi::c_ushort,
            high: 0x1ea5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea7 as std::ffi::c_ushort,
            high: 0x1ea7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea9 as std::ffi::c_ushort,
            high: 0x1ea9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eab as std::ffi::c_ushort,
            high: 0x1eab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ead as std::ffi::c_ushort,
            high: 0x1ead as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eaf as std::ffi::c_ushort,
            high: 0x1eaf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb1 as std::ffi::c_ushort,
            high: 0x1eb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb3 as std::ffi::c_ushort,
            high: 0x1eb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb5 as std::ffi::c_ushort,
            high: 0x1eb5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb7 as std::ffi::c_ushort,
            high: 0x1eb7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb9 as std::ffi::c_ushort,
            high: 0x1eb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ebb as std::ffi::c_ushort,
            high: 0x1ebb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ebd as std::ffi::c_ushort,
            high: 0x1ebd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ebf as std::ffi::c_ushort,
            high: 0x1ebf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec1 as std::ffi::c_ushort,
            high: 0x1ec1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec3 as std::ffi::c_ushort,
            high: 0x1ec3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec5 as std::ffi::c_ushort,
            high: 0x1ec5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec7 as std::ffi::c_ushort,
            high: 0x1ec7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec9 as std::ffi::c_ushort,
            high: 0x1ec9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ecb as std::ffi::c_ushort,
            high: 0x1ecb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ecd as std::ffi::c_ushort,
            high: 0x1ecd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ecf as std::ffi::c_ushort,
            high: 0x1ecf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed1 as std::ffi::c_ushort,
            high: 0x1ed1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed3 as std::ffi::c_ushort,
            high: 0x1ed3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed5 as std::ffi::c_ushort,
            high: 0x1ed5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed7 as std::ffi::c_ushort,
            high: 0x1ed7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed9 as std::ffi::c_ushort,
            high: 0x1ed9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1edb as std::ffi::c_ushort,
            high: 0x1edb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1edd as std::ffi::c_ushort,
            high: 0x1edd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1edf as std::ffi::c_ushort,
            high: 0x1edf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee1 as std::ffi::c_ushort,
            high: 0x1ee1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee3 as std::ffi::c_ushort,
            high: 0x1ee3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee5 as std::ffi::c_ushort,
            high: 0x1ee5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee7 as std::ffi::c_ushort,
            high: 0x1ee7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee9 as std::ffi::c_ushort,
            high: 0x1ee9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eeb as std::ffi::c_ushort,
            high: 0x1eeb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eed as std::ffi::c_ushort,
            high: 0x1eed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eef as std::ffi::c_ushort,
            high: 0x1eef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef1 as std::ffi::c_ushort,
            high: 0x1ef1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef3 as std::ffi::c_ushort,
            high: 0x1ef3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef5 as std::ffi::c_ushort,
            high: 0x1ef5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef7 as std::ffi::c_ushort,
            high: 0x1ef7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef9 as std::ffi::c_ushort,
            high: 0x1ef9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f00 as std::ffi::c_ushort,
            high: 0x1f07 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f10 as std::ffi::c_ushort,
            high: 0x1f15 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f20 as std::ffi::c_ushort,
            high: 0x1f27 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f30 as std::ffi::c_ushort,
            high: 0x1f37 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f40 as std::ffi::c_ushort,
            high: 0x1f45 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f50 as std::ffi::c_ushort,
            high: 0x1f57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f60 as std::ffi::c_ushort,
            high: 0x1f67 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f70 as std::ffi::c_ushort,
            high: 0x1f7d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f80 as std::ffi::c_ushort,
            high: 0x1f87 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f90 as std::ffi::c_ushort,
            high: 0x1f97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fa0 as std::ffi::c_ushort,
            high: 0x1fa7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fb0 as std::ffi::c_ushort,
            high: 0x1fb4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fb6 as std::ffi::c_ushort,
            high: 0x1fb7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbe as std::ffi::c_ushort,
            high: 0x1fbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc2 as std::ffi::c_ushort,
            high: 0x1fc4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc6 as std::ffi::c_ushort,
            high: 0x1fc7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd0 as std::ffi::c_ushort,
            high: 0x1fd3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd6 as std::ffi::c_ushort,
            high: 0x1fd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fe0 as std::ffi::c_ushort,
            high: 0x1fe7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff2 as std::ffi::c_ushort,
            high: 0x1ff4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff6 as std::ffi::c_ushort,
            high: 0x1ff7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2071 as std::ffi::c_ushort,
            high: 0x2071 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207f as std::ffi::c_ushort,
            high: 0x207f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x210a as std::ffi::c_ushort,
            high: 0x210a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x210e as std::ffi::c_ushort,
            high: 0x210f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2113 as std::ffi::c_ushort,
            high: 0x2113 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212f as std::ffi::c_ushort,
            high: 0x212f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2134 as std::ffi::c_ushort,
            high: 0x2134 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2139 as std::ffi::c_ushort,
            high: 0x2139 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213d as std::ffi::c_ushort,
            high: 0x213d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2146 as std::ffi::c_ushort,
            high: 0x2149 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb00 as std::ffi::c_ushort,
            high: 0xfb06 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb13 as std::ffi::c_ushort,
            high: 0xfb17 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff41 as std::ffi::c_ushort,
            high: 0xff5a as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "414:26"]
static mut xmlLlL: [xmlChLRange; 28] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10428 as std::ffi::c_uint,
            high: 0x1044f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d41a as std::ffi::c_uint,
            high: 0x1d433 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d44e as std::ffi::c_uint,
            high: 0x1d454 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d456 as std::ffi::c_uint,
            high: 0x1d467 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d482 as std::ffi::c_uint,
            high: 0x1d49b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4b6 as std::ffi::c_uint,
            high: 0x1d4b9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4bb as std::ffi::c_uint,
            high: 0x1d4bb as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4bd as std::ffi::c_uint,
            high: 0x1d4c3 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4c5 as std::ffi::c_uint,
            high: 0x1d4cf as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4ea as std::ffi::c_uint,
            high: 0x1d503 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d51e as std::ffi::c_uint,
            high: 0x1d537 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d552 as std::ffi::c_uint,
            high: 0x1d56b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d586 as std::ffi::c_uint,
            high: 0x1d59f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d5ba as std::ffi::c_uint,
            high: 0x1d5d3 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d5ee as std::ffi::c_uint,
            high: 0x1d607 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d622 as std::ffi::c_uint,
            high: 0x1d63b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d656 as std::ffi::c_uint,
            high: 0x1d66f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d68a as std::ffi::c_uint,
            high: 0x1d6a3 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6c2 as std::ffi::c_uint,
            high: 0x1d6da as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6dc as std::ffi::c_uint,
            high: 0x1d6e1 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6fc as std::ffi::c_uint,
            high: 0x1d714 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d716 as std::ffi::c_uint,
            high: 0x1d71b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d736 as std::ffi::c_uint,
            high: 0x1d74e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d750 as std::ffi::c_uint,
            high: 0x1d755 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d770 as std::ffi::c_uint,
            high: 0x1d788 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d78a as std::ffi::c_uint,
            high: 0x1d78f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7aa as std::ffi::c_uint,
            high: 0x1d7c2 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7c4 as std::ffi::c_uint,
            high: 0x1d7c9 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "424:24"]
static mut xmlLlG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 396 as std::ffi::c_int,
            nbLongRange: 28 as std::ffi::c_int,
            shortRange: xmlLlS.as_ptr(),
            longRange: xmlLlL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "426:26"]
static mut xmlLmS: [xmlChSRange; 20] = [
    {
        let mut init = _xmlChSRange {
            low: 0x2b0 as std::ffi::c_ushort,
            high: 0x2c1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c6 as std::ffi::c_ushort,
            high: 0x2d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e0 as std::ffi::c_ushort,
            high: 0x2e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ee as std::ffi::c_ushort,
            high: 0x2ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x37a as std::ffi::c_ushort,
            high: 0x37a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x559 as std::ffi::c_ushort,
            high: 0x559 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x640 as std::ffi::c_ushort,
            high: 0x640 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e5 as std::ffi::c_ushort,
            high: 0x6e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe46 as std::ffi::c_ushort,
            high: 0xe46 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec6 as std::ffi::c_ushort,
            high: 0xec6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d7 as std::ffi::c_ushort,
            high: 0x17d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1843 as std::ffi::c_ushort,
            high: 0x1843 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d2c as std::ffi::c_ushort,
            high: 0x1d61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3005 as std::ffi::c_ushort,
            high: 0x3005 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3031 as std::ffi::c_ushort,
            high: 0x3035 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303b as std::ffi::c_ushort,
            high: 0x303b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309d as std::ffi::c_ushort,
            high: 0x309e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30fc as std::ffi::c_ushort,
            high: 0x30fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff70 as std::ffi::c_ushort,
            high: 0xff70 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff9e as std::ffi::c_ushort,
            high: 0xff9f as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "432:24"]
static mut xmlLmG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 20 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlLmS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "434:26"]
static mut xmlLoS: [xmlChSRange; 211] = [
    {
        let mut init = _xmlChSRange {
            low: 0x1bb as std::ffi::c_ushort,
            high: 0x1bb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c0 as std::ffi::c_ushort,
            high: 0x1c3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5d0 as std::ffi::c_ushort,
            high: 0x5ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5f0 as std::ffi::c_ushort,
            high: 0x5f2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x621 as std::ffi::c_ushort,
            high: 0x63a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x641 as std::ffi::c_ushort,
            high: 0x64a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x66e as std::ffi::c_ushort,
            high: 0x66f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x671 as std::ffi::c_ushort,
            high: 0x6d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d5 as std::ffi::c_ushort,
            high: 0x6d5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ee as std::ffi::c_ushort,
            high: 0x6ef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6fa as std::ffi::c_ushort,
            high: 0x6fc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ff as std::ffi::c_ushort,
            high: 0x6ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x710 as std::ffi::c_ushort,
            high: 0x710 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x712 as std::ffi::c_ushort,
            high: 0x72f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x74d as std::ffi::c_ushort,
            high: 0x74f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x780 as std::ffi::c_ushort,
            high: 0x7a5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7b1 as std::ffi::c_ushort,
            high: 0x7b1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x904 as std::ffi::c_ushort,
            high: 0x939 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93d as std::ffi::c_ushort,
            high: 0x93d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x950 as std::ffi::c_ushort,
            high: 0x950 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x958 as std::ffi::c_ushort,
            high: 0x961 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x985 as std::ffi::c_ushort,
            high: 0x98c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x98f as std::ffi::c_ushort,
            high: 0x990 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x993 as std::ffi::c_ushort,
            high: 0x9a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9aa as std::ffi::c_ushort,
            high: 0x9b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9b2 as std::ffi::c_ushort,
            high: 0x9b2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9b6 as std::ffi::c_ushort,
            high: 0x9b9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9bd as std::ffi::c_ushort,
            high: 0x9bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9dc as std::ffi::c_ushort,
            high: 0x9dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9df as std::ffi::c_ushort,
            high: 0x9e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f0 as std::ffi::c_ushort,
            high: 0x9f1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa05 as std::ffi::c_ushort,
            high: 0xa0a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa0f as std::ffi::c_ushort,
            high: 0xa10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa13 as std::ffi::c_ushort,
            high: 0xa28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa2a as std::ffi::c_ushort,
            high: 0xa30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa32 as std::ffi::c_ushort,
            high: 0xa33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa35 as std::ffi::c_ushort,
            high: 0xa36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa38 as std::ffi::c_ushort,
            high: 0xa39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa59 as std::ffi::c_ushort,
            high: 0xa5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa5e as std::ffi::c_ushort,
            high: 0xa5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa72 as std::ffi::c_ushort,
            high: 0xa74 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa85 as std::ffi::c_ushort,
            high: 0xa8d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa8f as std::ffi::c_ushort,
            high: 0xa91 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa93 as std::ffi::c_ushort,
            high: 0xaa8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaaa as std::ffi::c_ushort,
            high: 0xab0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xab2 as std::ffi::c_ushort,
            high: 0xab3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xab5 as std::ffi::c_ushort,
            high: 0xab9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabd as std::ffi::c_ushort,
            high: 0xabd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xad0 as std::ffi::c_ushort,
            high: 0xad0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae0 as std::ffi::c_ushort,
            high: 0xae1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb05 as std::ffi::c_ushort,
            high: 0xb0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb0f as std::ffi::c_ushort,
            high: 0xb10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb13 as std::ffi::c_ushort,
            high: 0xb28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb2a as std::ffi::c_ushort,
            high: 0xb30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb32 as std::ffi::c_ushort,
            high: 0xb33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb35 as std::ffi::c_ushort,
            high: 0xb39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3d as std::ffi::c_ushort,
            high: 0xb3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5c as std::ffi::c_ushort,
            high: 0xb5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb5f as std::ffi::c_ushort,
            high: 0xb61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb71 as std::ffi::c_ushort,
            high: 0xb71 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb83 as std::ffi::c_ushort,
            high: 0xb83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb85 as std::ffi::c_ushort,
            high: 0xb8a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb8e as std::ffi::c_ushort,
            high: 0xb90 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb92 as std::ffi::c_ushort,
            high: 0xb95 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb99 as std::ffi::c_ushort,
            high: 0xb9a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9c as std::ffi::c_ushort,
            high: 0xb9c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9e as std::ffi::c_ushort,
            high: 0xb9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba3 as std::ffi::c_ushort,
            high: 0xba4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xba8 as std::ffi::c_ushort,
            high: 0xbaa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbae as std::ffi::c_ushort,
            high: 0xbb5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbb7 as std::ffi::c_ushort,
            high: 0xbb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc05 as std::ffi::c_ushort,
            high: 0xc0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc0e as std::ffi::c_ushort,
            high: 0xc10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc12 as std::ffi::c_ushort,
            high: 0xc28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc2a as std::ffi::c_ushort,
            high: 0xc33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc35 as std::ffi::c_ushort,
            high: 0xc39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc60 as std::ffi::c_ushort,
            high: 0xc61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc85 as std::ffi::c_ushort,
            high: 0xc8c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc8e as std::ffi::c_ushort,
            high: 0xc90 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc92 as std::ffi::c_ushort,
            high: 0xca8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcaa as std::ffi::c_ushort,
            high: 0xcb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcb5 as std::ffi::c_ushort,
            high: 0xcb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbd as std::ffi::c_ushort,
            high: 0xcbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcde as std::ffi::c_ushort,
            high: 0xcde as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xce0 as std::ffi::c_ushort,
            high: 0xce1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd05 as std::ffi::c_ushort,
            high: 0xd0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd0e as std::ffi::c_ushort,
            high: 0xd10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd12 as std::ffi::c_ushort,
            high: 0xd28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd2a as std::ffi::c_ushort,
            high: 0xd39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd60 as std::ffi::c_ushort,
            high: 0xd61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd85 as std::ffi::c_ushort,
            high: 0xd96 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd9a as std::ffi::c_ushort,
            high: 0xdb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdb3 as std::ffi::c_ushort,
            high: 0xdbb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdbd as std::ffi::c_ushort,
            high: 0xdbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdc0 as std::ffi::c_ushort,
            high: 0xdc6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe01 as std::ffi::c_ushort,
            high: 0xe30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe32 as std::ffi::c_ushort,
            high: 0xe33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe40 as std::ffi::c_ushort,
            high: 0xe45 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe81 as std::ffi::c_ushort,
            high: 0xe82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe84 as std::ffi::c_ushort,
            high: 0xe84 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe87 as std::ffi::c_ushort,
            high: 0xe88 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe8a as std::ffi::c_ushort,
            high: 0xe8a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe8d as std::ffi::c_ushort,
            high: 0xe8d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe94 as std::ffi::c_ushort,
            high: 0xe97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe99 as std::ffi::c_ushort,
            high: 0xe9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea1 as std::ffi::c_ushort,
            high: 0xea3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea5 as std::ffi::c_ushort,
            high: 0xea5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xea7 as std::ffi::c_ushort,
            high: 0xea7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeaa as std::ffi::c_ushort,
            high: 0xeab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xead as std::ffi::c_ushort,
            high: 0xeb0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb2 as std::ffi::c_ushort,
            high: 0xeb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xebd as std::ffi::c_ushort,
            high: 0xebd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec0 as std::ffi::c_ushort,
            high: 0xec4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xedc as std::ffi::c_ushort,
            high: 0xedd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf00 as std::ffi::c_ushort,
            high: 0xf00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf40 as std::ffi::c_ushort,
            high: 0xf47 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf49 as std::ffi::c_ushort,
            high: 0xf6a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf88 as std::ffi::c_ushort,
            high: 0xf8b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1000 as std::ffi::c_ushort,
            high: 0x1021 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1023 as std::ffi::c_ushort,
            high: 0x1027 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1029 as std::ffi::c_ushort,
            high: 0x102a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1050 as std::ffi::c_ushort,
            high: 0x1055 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10d0 as std::ffi::c_ushort,
            high: 0x10f8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1100 as std::ffi::c_ushort,
            high: 0x1159 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x115f as std::ffi::c_ushort,
            high: 0x11a2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11a8 as std::ffi::c_ushort,
            high: 0x11f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1200 as std::ffi::c_ushort,
            high: 0x1206 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1208 as std::ffi::c_ushort,
            high: 0x1246 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1248 as std::ffi::c_ushort,
            high: 0x1248 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x124a as std::ffi::c_ushort,
            high: 0x124d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1250 as std::ffi::c_ushort,
            high: 0x1256 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1258 as std::ffi::c_ushort,
            high: 0x1258 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x125a as std::ffi::c_ushort,
            high: 0x125d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1260 as std::ffi::c_ushort,
            high: 0x1286 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1288 as std::ffi::c_ushort,
            high: 0x1288 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x128a as std::ffi::c_ushort,
            high: 0x128d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1290 as std::ffi::c_ushort,
            high: 0x12ae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b0 as std::ffi::c_ushort,
            high: 0x12b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b2 as std::ffi::c_ushort,
            high: 0x12b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12b8 as std::ffi::c_ushort,
            high: 0x12be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c0 as std::ffi::c_ushort,
            high: 0x12c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c2 as std::ffi::c_ushort,
            high: 0x12c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c8 as std::ffi::c_ushort,
            high: 0x12ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12d0 as std::ffi::c_ushort,
            high: 0x12d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12d8 as std::ffi::c_ushort,
            high: 0x12ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12f0 as std::ffi::c_ushort,
            high: 0x130e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1310 as std::ffi::c_ushort,
            high: 0x1310 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1312 as std::ffi::c_ushort,
            high: 0x1315 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1318 as std::ffi::c_ushort,
            high: 0x131e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1320 as std::ffi::c_ushort,
            high: 0x1346 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1348 as std::ffi::c_ushort,
            high: 0x135a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13a0 as std::ffi::c_ushort,
            high: 0x13f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1401 as std::ffi::c_ushort,
            high: 0x166c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x166f as std::ffi::c_ushort,
            high: 0x1676 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1681 as std::ffi::c_ushort,
            high: 0x169a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16a0 as std::ffi::c_ushort,
            high: 0x16ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1700 as std::ffi::c_ushort,
            high: 0x170c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x170e as std::ffi::c_ushort,
            high: 0x1711 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1720 as std::ffi::c_ushort,
            high: 0x1731 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1740 as std::ffi::c_ushort,
            high: 0x1751 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1760 as std::ffi::c_ushort,
            high: 0x176c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x176e as std::ffi::c_ushort,
            high: 0x1770 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1780 as std::ffi::c_ushort,
            high: 0x17b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17dc as std::ffi::c_ushort,
            high: 0x17dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1820 as std::ffi::c_ushort,
            high: 0x1842 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1844 as std::ffi::c_ushort,
            high: 0x1877 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1880 as std::ffi::c_ushort,
            high: 0x18a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1900 as std::ffi::c_ushort,
            high: 0x191c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1950 as std::ffi::c_ushort,
            high: 0x196d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1970 as std::ffi::c_ushort,
            high: 0x1974 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2135 as std::ffi::c_ushort,
            high: 0x2138 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3006 as std::ffi::c_ushort,
            high: 0x3006 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303c as std::ffi::c_ushort,
            high: 0x303c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3041 as std::ffi::c_ushort,
            high: 0x3096 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309f as std::ffi::c_ushort,
            high: 0x309f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30a1 as std::ffi::c_ushort,
            high: 0x30fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30ff as std::ffi::c_ushort,
            high: 0x30ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3105 as std::ffi::c_ushort,
            high: 0x312c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3131 as std::ffi::c_ushort,
            high: 0x318e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x31a0 as std::ffi::c_ushort,
            high: 0x31b7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x31f0 as std::ffi::c_ushort,
            high: 0x31ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3400 as std::ffi::c_ushort,
            high: 0x3400 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4db5 as std::ffi::c_ushort,
            high: 0x4db5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e00 as std::ffi::c_ushort,
            high: 0x4e00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9fa5 as std::ffi::c_ushort,
            high: 0x9fa5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa000 as std::ffi::c_ushort,
            high: 0xa48c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac00 as std::ffi::c_ushort,
            high: 0xac00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd7a3 as std::ffi::c_ushort,
            high: 0xd7a3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf900 as std::ffi::c_ushort,
            high: 0xfa2d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfa30 as std::ffi::c_ushort,
            high: 0xfa6a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1d as std::ffi::c_ushort,
            high: 0xfb1d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1f as std::ffi::c_ushort,
            high: 0xfb28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb2a as std::ffi::c_ushort,
            high: 0xfb36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb38 as std::ffi::c_ushort,
            high: 0xfb3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb3e as std::ffi::c_ushort,
            high: 0xfb3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb40 as std::ffi::c_ushort,
            high: 0xfb41 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb43 as std::ffi::c_ushort,
            high: 0xfb44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb46 as std::ffi::c_ushort,
            high: 0xfbb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfbd3 as std::ffi::c_ushort,
            high: 0xfd3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd50 as std::ffi::c_ushort,
            high: 0xfd8f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd92 as std::ffi::c_ushort,
            high: 0xfdc7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfdf0 as std::ffi::c_ushort,
            high: 0xfdfb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe70 as std::ffi::c_ushort,
            high: 0xfe74 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe76 as std::ffi::c_ushort,
            high: 0xfefc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff66 as std::ffi::c_ushort,
            high: 0xff6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff71 as std::ffi::c_ushort,
            high: 0xff9d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffa0 as std::ffi::c_ushort,
            high: 0xffbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffc2 as std::ffi::c_ushort,
            high: 0xffc7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffca as std::ffi::c_ushort,
            high: 0xffcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffd2 as std::ffi::c_ushort,
            high: 0xffd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffda as std::ffi::c_ushort,
            high: 0xffdc as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "488:26"]
static mut xmlLoL: [xmlChLRange; 20] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10000 as std::ffi::c_uint,
            high: 0x1000b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1000d as std::ffi::c_uint,
            high: 0x10026 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10028 as std::ffi::c_uint,
            high: 0x1003a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1003c as std::ffi::c_uint,
            high: 0x1003d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1003f as std::ffi::c_uint,
            high: 0x1004d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10050 as std::ffi::c_uint,
            high: 0x1005d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10080 as std::ffi::c_uint,
            high: 0x100fa as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10300 as std::ffi::c_uint,
            high: 0x1031e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10330 as std::ffi::c_uint,
            high: 0x10349 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10380 as std::ffi::c_uint,
            high: 0x1039d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10450 as std::ffi::c_uint,
            high: 0x1049d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10800 as std::ffi::c_uint,
            high: 0x10805 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10808 as std::ffi::c_uint,
            high: 0x10808 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1080a as std::ffi::c_uint,
            high: 0x10835 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10837 as std::ffi::c_uint,
            high: 0x10838 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1083c as std::ffi::c_uint,
            high: 0x1083c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1083f as std::ffi::c_uint,
            high: 0x1083f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x20000 as std::ffi::c_uint,
            high: 0x20000 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x2a6d6 as std::ffi::c_uint,
            high: 0x2a6d6 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x2f800 as std::ffi::c_uint,
            high: 0x2fa1d as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "495:24"]
static mut xmlLoG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 211 as std::ffi::c_int,
            nbLongRange: 20 as std::ffi::c_int,
            shortRange: xmlLoS.as_ptr(),
            longRange: xmlLoL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "497:26"]
static mut xmlLtS: [xmlChSRange; 10] = [
    {
        let mut init = _xmlChSRange {
            low: 0x1c5 as std::ffi::c_ushort,
            high: 0x1c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c8 as std::ffi::c_ushort,
            high: 0x1c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1cb as std::ffi::c_ushort,
            high: 0x1cb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f2 as std::ffi::c_ushort,
            high: 0x1f2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f88 as std::ffi::c_ushort,
            high: 0x1f8f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f98 as std::ffi::c_ushort,
            high: 0x1f9f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fa8 as std::ffi::c_ushort,
            high: 0x1faf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbc as std::ffi::c_ushort,
            high: 0x1fbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fcc as std::ffi::c_ushort,
            high: 0x1fcc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ffc as std::ffi::c_ushort,
            high: 0x1ffc as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "500:24"]
static mut xmlLtG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 10 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlLtS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "502:26"]
static mut xmlLuS: [xmlChSRange; 390] = [
    {
        let mut init = _xmlChSRange {
            low: 0x41 as std::ffi::c_ushort,
            high: 0x5a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc0 as std::ffi::c_ushort,
            high: 0xd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd8 as std::ffi::c_ushort,
            high: 0xde as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x100 as std::ffi::c_ushort,
            high: 0x100 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x102 as std::ffi::c_ushort,
            high: 0x102 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x104 as std::ffi::c_ushort,
            high: 0x104 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x106 as std::ffi::c_ushort,
            high: 0x106 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x108 as std::ffi::c_ushort,
            high: 0x108 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10a as std::ffi::c_ushort,
            high: 0x10a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10c as std::ffi::c_ushort,
            high: 0x10c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10e as std::ffi::c_ushort,
            high: 0x10e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x110 as std::ffi::c_ushort,
            high: 0x110 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x112 as std::ffi::c_ushort,
            high: 0x112 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x114 as std::ffi::c_ushort,
            high: 0x114 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x116 as std::ffi::c_ushort,
            high: 0x116 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x118 as std::ffi::c_ushort,
            high: 0x118 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11a as std::ffi::c_ushort,
            high: 0x11a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11c as std::ffi::c_ushort,
            high: 0x11c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11e as std::ffi::c_ushort,
            high: 0x11e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x120 as std::ffi::c_ushort,
            high: 0x120 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x122 as std::ffi::c_ushort,
            high: 0x122 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x124 as std::ffi::c_ushort,
            high: 0x124 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x126 as std::ffi::c_ushort,
            high: 0x126 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x128 as std::ffi::c_ushort,
            high: 0x128 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12a as std::ffi::c_ushort,
            high: 0x12a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12c as std::ffi::c_ushort,
            high: 0x12c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x12e as std::ffi::c_ushort,
            high: 0x12e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x130 as std::ffi::c_ushort,
            high: 0x130 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x132 as std::ffi::c_ushort,
            high: 0x132 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x134 as std::ffi::c_ushort,
            high: 0x134 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x136 as std::ffi::c_ushort,
            high: 0x136 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x139 as std::ffi::c_ushort,
            high: 0x139 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13b as std::ffi::c_ushort,
            high: 0x13b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13d as std::ffi::c_ushort,
            high: 0x13d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x13f as std::ffi::c_ushort,
            high: 0x13f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x141 as std::ffi::c_ushort,
            high: 0x141 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x143 as std::ffi::c_ushort,
            high: 0x143 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x145 as std::ffi::c_ushort,
            high: 0x145 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x147 as std::ffi::c_ushort,
            high: 0x147 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14a as std::ffi::c_ushort,
            high: 0x14a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14c as std::ffi::c_ushort,
            high: 0x14c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14e as std::ffi::c_ushort,
            high: 0x14e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x150 as std::ffi::c_ushort,
            high: 0x150 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x152 as std::ffi::c_ushort,
            high: 0x152 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x154 as std::ffi::c_ushort,
            high: 0x154 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x156 as std::ffi::c_ushort,
            high: 0x156 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x158 as std::ffi::c_ushort,
            high: 0x158 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15a as std::ffi::c_ushort,
            high: 0x15a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15c as std::ffi::c_ushort,
            high: 0x15c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x15e as std::ffi::c_ushort,
            high: 0x15e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x160 as std::ffi::c_ushort,
            high: 0x160 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x162 as std::ffi::c_ushort,
            high: 0x162 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x164 as std::ffi::c_ushort,
            high: 0x164 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x166 as std::ffi::c_ushort,
            high: 0x166 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x168 as std::ffi::c_ushort,
            high: 0x168 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16a as std::ffi::c_ushort,
            high: 0x16a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16c as std::ffi::c_ushort,
            high: 0x16c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16e as std::ffi::c_ushort,
            high: 0x16e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x170 as std::ffi::c_ushort,
            high: 0x170 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x172 as std::ffi::c_ushort,
            high: 0x172 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x174 as std::ffi::c_ushort,
            high: 0x174 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x176 as std::ffi::c_ushort,
            high: 0x176 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x178 as std::ffi::c_ushort,
            high: 0x179 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b as std::ffi::c_ushort,
            high: 0x17b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d as std::ffi::c_ushort,
            high: 0x17d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x181 as std::ffi::c_ushort,
            high: 0x182 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x184 as std::ffi::c_ushort,
            high: 0x184 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x186 as std::ffi::c_ushort,
            high: 0x187 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x189 as std::ffi::c_ushort,
            high: 0x18b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x18e as std::ffi::c_ushort,
            high: 0x191 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x193 as std::ffi::c_ushort,
            high: 0x194 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x196 as std::ffi::c_ushort,
            high: 0x198 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x19c as std::ffi::c_ushort,
            high: 0x19d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x19f as std::ffi::c_ushort,
            high: 0x1a0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a2 as std::ffi::c_ushort,
            high: 0x1a2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a4 as std::ffi::c_ushort,
            high: 0x1a4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a6 as std::ffi::c_ushort,
            high: 0x1a7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1a9 as std::ffi::c_ushort,
            high: 0x1a9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ac as std::ffi::c_ushort,
            high: 0x1ac as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ae as std::ffi::c_ushort,
            high: 0x1af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b1 as std::ffi::c_ushort,
            high: 0x1b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b5 as std::ffi::c_ushort,
            high: 0x1b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1b7 as std::ffi::c_ushort,
            high: 0x1b8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1bc as std::ffi::c_ushort,
            high: 0x1bc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c4 as std::ffi::c_ushort,
            high: 0x1c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1c7 as std::ffi::c_ushort,
            high: 0x1c7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ca as std::ffi::c_ushort,
            high: 0x1ca as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1cd as std::ffi::c_ushort,
            high: 0x1cd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1cf as std::ffi::c_ushort,
            high: 0x1cf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d1 as std::ffi::c_ushort,
            high: 0x1d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d3 as std::ffi::c_ushort,
            high: 0x1d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d5 as std::ffi::c_ushort,
            high: 0x1d5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d7 as std::ffi::c_ushort,
            high: 0x1d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1d9 as std::ffi::c_ushort,
            high: 0x1d9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1db as std::ffi::c_ushort,
            high: 0x1db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1de as std::ffi::c_ushort,
            high: 0x1de as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0 as std::ffi::c_ushort,
            high: 0x1e0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2 as std::ffi::c_ushort,
            high: 0x1e2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4 as std::ffi::c_ushort,
            high: 0x1e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6 as std::ffi::c_ushort,
            high: 0x1e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8 as std::ffi::c_ushort,
            high: 0x1e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea as std::ffi::c_ushort,
            high: 0x1ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec as std::ffi::c_ushort,
            high: 0x1ec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee as std::ffi::c_ushort,
            high: 0x1ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f1 as std::ffi::c_ushort,
            high: 0x1f1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f4 as std::ffi::c_ushort,
            high: 0x1f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f6 as std::ffi::c_ushort,
            high: 0x1f8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fa as std::ffi::c_ushort,
            high: 0x1fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc as std::ffi::c_ushort,
            high: 0x1fc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fe as std::ffi::c_ushort,
            high: 0x1fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x200 as std::ffi::c_ushort,
            high: 0x200 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x202 as std::ffi::c_ushort,
            high: 0x202 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x204 as std::ffi::c_ushort,
            high: 0x204 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x206 as std::ffi::c_ushort,
            high: 0x206 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208 as std::ffi::c_ushort,
            high: 0x208 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20a as std::ffi::c_ushort,
            high: 0x20a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20c as std::ffi::c_ushort,
            high: 0x20c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20e as std::ffi::c_ushort,
            high: 0x20e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x210 as std::ffi::c_ushort,
            high: 0x210 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212 as std::ffi::c_ushort,
            high: 0x212 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x214 as std::ffi::c_ushort,
            high: 0x214 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x216 as std::ffi::c_ushort,
            high: 0x216 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x218 as std::ffi::c_ushort,
            high: 0x218 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a as std::ffi::c_ushort,
            high: 0x21a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21c as std::ffi::c_ushort,
            high: 0x21c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21e as std::ffi::c_ushort,
            high: 0x21e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x220 as std::ffi::c_ushort,
            high: 0x220 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x222 as std::ffi::c_ushort,
            high: 0x222 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x224 as std::ffi::c_ushort,
            high: 0x224 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x226 as std::ffi::c_ushort,
            high: 0x226 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x228 as std::ffi::c_ushort,
            high: 0x228 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22a as std::ffi::c_ushort,
            high: 0x22a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22c as std::ffi::c_ushort,
            high: 0x22c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x22e as std::ffi::c_ushort,
            high: 0x22e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x230 as std::ffi::c_ushort,
            high: 0x230 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x232 as std::ffi::c_ushort,
            high: 0x232 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x386 as std::ffi::c_ushort,
            high: 0x386 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x388 as std::ffi::c_ushort,
            high: 0x38a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x38c as std::ffi::c_ushort,
            high: 0x38c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x38e as std::ffi::c_ushort,
            high: 0x38f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x391 as std::ffi::c_ushort,
            high: 0x3a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3a3 as std::ffi::c_ushort,
            high: 0x3ab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d2 as std::ffi::c_ushort,
            high: 0x3d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3d8 as std::ffi::c_ushort,
            high: 0x3d8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3da as std::ffi::c_ushort,
            high: 0x3da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3dc as std::ffi::c_ushort,
            high: 0x3dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3de as std::ffi::c_ushort,
            high: 0x3de as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e0 as std::ffi::c_ushort,
            high: 0x3e0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e2 as std::ffi::c_ushort,
            high: 0x3e2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e4 as std::ffi::c_ushort,
            high: 0x3e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e6 as std::ffi::c_ushort,
            high: 0x3e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3e8 as std::ffi::c_ushort,
            high: 0x3e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ea as std::ffi::c_ushort,
            high: 0x3ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ec as std::ffi::c_ushort,
            high: 0x3ec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3ee as std::ffi::c_ushort,
            high: 0x3ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f4 as std::ffi::c_ushort,
            high: 0x3f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f7 as std::ffi::c_ushort,
            high: 0x3f7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f9 as std::ffi::c_ushort,
            high: 0x3fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x400 as std::ffi::c_ushort,
            high: 0x42f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x460 as std::ffi::c_ushort,
            high: 0x460 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x462 as std::ffi::c_ushort,
            high: 0x462 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x464 as std::ffi::c_ushort,
            high: 0x464 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x466 as std::ffi::c_ushort,
            high: 0x466 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x468 as std::ffi::c_ushort,
            high: 0x468 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46a as std::ffi::c_ushort,
            high: 0x46a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46c as std::ffi::c_ushort,
            high: 0x46c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x46e as std::ffi::c_ushort,
            high: 0x46e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x470 as std::ffi::c_ushort,
            high: 0x470 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x472 as std::ffi::c_ushort,
            high: 0x472 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x474 as std::ffi::c_ushort,
            high: 0x474 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x476 as std::ffi::c_ushort,
            high: 0x476 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x478 as std::ffi::c_ushort,
            high: 0x478 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47a as std::ffi::c_ushort,
            high: 0x47a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47c as std::ffi::c_ushort,
            high: 0x47c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x47e as std::ffi::c_ushort,
            high: 0x47e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x480 as std::ffi::c_ushort,
            high: 0x480 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48a as std::ffi::c_ushort,
            high: 0x48a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48c as std::ffi::c_ushort,
            high: 0x48c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x48e as std::ffi::c_ushort,
            high: 0x48e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x490 as std::ffi::c_ushort,
            high: 0x490 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x492 as std::ffi::c_ushort,
            high: 0x492 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x494 as std::ffi::c_ushort,
            high: 0x494 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x496 as std::ffi::c_ushort,
            high: 0x496 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x498 as std::ffi::c_ushort,
            high: 0x498 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49a as std::ffi::c_ushort,
            high: 0x49a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49c as std::ffi::c_ushort,
            high: 0x49c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x49e as std::ffi::c_ushort,
            high: 0x49e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a0 as std::ffi::c_ushort,
            high: 0x4a0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a2 as std::ffi::c_ushort,
            high: 0x4a2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a4 as std::ffi::c_ushort,
            high: 0x4a4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a6 as std::ffi::c_ushort,
            high: 0x4a6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4a8 as std::ffi::c_ushort,
            high: 0x4a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4aa as std::ffi::c_ushort,
            high: 0x4aa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ac as std::ffi::c_ushort,
            high: 0x4ac as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ae as std::ffi::c_ushort,
            high: 0x4ae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b0 as std::ffi::c_ushort,
            high: 0x4b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b2 as std::ffi::c_ushort,
            high: 0x4b2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b4 as std::ffi::c_ushort,
            high: 0x4b4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b6 as std::ffi::c_ushort,
            high: 0x4b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4b8 as std::ffi::c_ushort,
            high: 0x4b8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ba as std::ffi::c_ushort,
            high: 0x4ba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4bc as std::ffi::c_ushort,
            high: 0x4bc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4be as std::ffi::c_ushort,
            high: 0x4be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c0 as std::ffi::c_ushort,
            high: 0x4c1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c3 as std::ffi::c_ushort,
            high: 0x4c3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c5 as std::ffi::c_ushort,
            high: 0x4c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c7 as std::ffi::c_ushort,
            high: 0x4c7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c9 as std::ffi::c_ushort,
            high: 0x4c9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4cb as std::ffi::c_ushort,
            high: 0x4cb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4cd as std::ffi::c_ushort,
            high: 0x4cd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d0 as std::ffi::c_ushort,
            high: 0x4d0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d2 as std::ffi::c_ushort,
            high: 0x4d2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d4 as std::ffi::c_ushort,
            high: 0x4d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d6 as std::ffi::c_ushort,
            high: 0x4d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d8 as std::ffi::c_ushort,
            high: 0x4d8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4da as std::ffi::c_ushort,
            high: 0x4da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4dc as std::ffi::c_ushort,
            high: 0x4dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4de as std::ffi::c_ushort,
            high: 0x4de as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e0 as std::ffi::c_ushort,
            high: 0x4e0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e2 as std::ffi::c_ushort,
            high: 0x4e2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e4 as std::ffi::c_ushort,
            high: 0x4e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e6 as std::ffi::c_ushort,
            high: 0x4e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4e8 as std::ffi::c_ushort,
            high: 0x4e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ea as std::ffi::c_ushort,
            high: 0x4ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ec as std::ffi::c_ushort,
            high: 0x4ec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ee as std::ffi::c_ushort,
            high: 0x4ee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f0 as std::ffi::c_ushort,
            high: 0x4f0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f2 as std::ffi::c_ushort,
            high: 0x4f2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f4 as std::ffi::c_ushort,
            high: 0x4f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4f8 as std::ffi::c_ushort,
            high: 0x4f8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x500 as std::ffi::c_ushort,
            high: 0x500 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x502 as std::ffi::c_ushort,
            high: 0x502 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x504 as std::ffi::c_ushort,
            high: 0x504 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x506 as std::ffi::c_ushort,
            high: 0x506 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x508 as std::ffi::c_ushort,
            high: 0x508 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50a as std::ffi::c_ushort,
            high: 0x50a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50c as std::ffi::c_ushort,
            high: 0x50c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x50e as std::ffi::c_ushort,
            high: 0x50e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x531 as std::ffi::c_ushort,
            high: 0x556 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10a0 as std::ffi::c_ushort,
            high: 0x10c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e00 as std::ffi::c_ushort,
            high: 0x1e00 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e02 as std::ffi::c_ushort,
            high: 0x1e02 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e04 as std::ffi::c_ushort,
            high: 0x1e04 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e06 as std::ffi::c_ushort,
            high: 0x1e06 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e08 as std::ffi::c_ushort,
            high: 0x1e08 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0a as std::ffi::c_ushort,
            high: 0x1e0a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0c as std::ffi::c_ushort,
            high: 0x1e0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e0e as std::ffi::c_ushort,
            high: 0x1e0e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e10 as std::ffi::c_ushort,
            high: 0x1e10 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e12 as std::ffi::c_ushort,
            high: 0x1e12 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e14 as std::ffi::c_ushort,
            high: 0x1e14 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e16 as std::ffi::c_ushort,
            high: 0x1e16 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e18 as std::ffi::c_ushort,
            high: 0x1e18 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1a as std::ffi::c_ushort,
            high: 0x1e1a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1c as std::ffi::c_ushort,
            high: 0x1e1c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e1e as std::ffi::c_ushort,
            high: 0x1e1e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e20 as std::ffi::c_ushort,
            high: 0x1e20 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e22 as std::ffi::c_ushort,
            high: 0x1e22 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e24 as std::ffi::c_ushort,
            high: 0x1e24 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e26 as std::ffi::c_ushort,
            high: 0x1e26 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e28 as std::ffi::c_ushort,
            high: 0x1e28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2a as std::ffi::c_ushort,
            high: 0x1e2a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2c as std::ffi::c_ushort,
            high: 0x1e2c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e2e as std::ffi::c_ushort,
            high: 0x1e2e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e30 as std::ffi::c_ushort,
            high: 0x1e30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e32 as std::ffi::c_ushort,
            high: 0x1e32 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e34 as std::ffi::c_ushort,
            high: 0x1e34 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e36 as std::ffi::c_ushort,
            high: 0x1e36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e38 as std::ffi::c_ushort,
            high: 0x1e38 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3a as std::ffi::c_ushort,
            high: 0x1e3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3c as std::ffi::c_ushort,
            high: 0x1e3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e3e as std::ffi::c_ushort,
            high: 0x1e3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e40 as std::ffi::c_ushort,
            high: 0x1e40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e42 as std::ffi::c_ushort,
            high: 0x1e42 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e44 as std::ffi::c_ushort,
            high: 0x1e44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e46 as std::ffi::c_ushort,
            high: 0x1e46 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e48 as std::ffi::c_ushort,
            high: 0x1e48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4a as std::ffi::c_ushort,
            high: 0x1e4a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4c as std::ffi::c_ushort,
            high: 0x1e4c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e4e as std::ffi::c_ushort,
            high: 0x1e4e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e50 as std::ffi::c_ushort,
            high: 0x1e50 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e52 as std::ffi::c_ushort,
            high: 0x1e52 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e54 as std::ffi::c_ushort,
            high: 0x1e54 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e56 as std::ffi::c_ushort,
            high: 0x1e56 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e58 as std::ffi::c_ushort,
            high: 0x1e58 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5a as std::ffi::c_ushort,
            high: 0x1e5a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5c as std::ffi::c_ushort,
            high: 0x1e5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e5e as std::ffi::c_ushort,
            high: 0x1e5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e60 as std::ffi::c_ushort,
            high: 0x1e60 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e62 as std::ffi::c_ushort,
            high: 0x1e62 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e64 as std::ffi::c_ushort,
            high: 0x1e64 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e66 as std::ffi::c_ushort,
            high: 0x1e66 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e68 as std::ffi::c_ushort,
            high: 0x1e68 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6a as std::ffi::c_ushort,
            high: 0x1e6a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6c as std::ffi::c_ushort,
            high: 0x1e6c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e6e as std::ffi::c_ushort,
            high: 0x1e6e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e70 as std::ffi::c_ushort,
            high: 0x1e70 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e72 as std::ffi::c_ushort,
            high: 0x1e72 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e74 as std::ffi::c_ushort,
            high: 0x1e74 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e76 as std::ffi::c_ushort,
            high: 0x1e76 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e78 as std::ffi::c_ushort,
            high: 0x1e78 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7a as std::ffi::c_ushort,
            high: 0x1e7a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7c as std::ffi::c_ushort,
            high: 0x1e7c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e7e as std::ffi::c_ushort,
            high: 0x1e7e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e80 as std::ffi::c_ushort,
            high: 0x1e80 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e82 as std::ffi::c_ushort,
            high: 0x1e82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e84 as std::ffi::c_ushort,
            high: 0x1e84 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e86 as std::ffi::c_ushort,
            high: 0x1e86 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e88 as std::ffi::c_ushort,
            high: 0x1e88 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8a as std::ffi::c_ushort,
            high: 0x1e8a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8c as std::ffi::c_ushort,
            high: 0x1e8c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e8e as std::ffi::c_ushort,
            high: 0x1e8e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e90 as std::ffi::c_ushort,
            high: 0x1e90 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e92 as std::ffi::c_ushort,
            high: 0x1e92 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1e94 as std::ffi::c_ushort,
            high: 0x1e94 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea0 as std::ffi::c_ushort,
            high: 0x1ea0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea2 as std::ffi::c_ushort,
            high: 0x1ea2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea4 as std::ffi::c_ushort,
            high: 0x1ea4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea6 as std::ffi::c_ushort,
            high: 0x1ea6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ea8 as std::ffi::c_ushort,
            high: 0x1ea8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eaa as std::ffi::c_ushort,
            high: 0x1eaa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eac as std::ffi::c_ushort,
            high: 0x1eac as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eae as std::ffi::c_ushort,
            high: 0x1eae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb0 as std::ffi::c_ushort,
            high: 0x1eb0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb2 as std::ffi::c_ushort,
            high: 0x1eb2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb4 as std::ffi::c_ushort,
            high: 0x1eb4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb6 as std::ffi::c_ushort,
            high: 0x1eb6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eb8 as std::ffi::c_ushort,
            high: 0x1eb8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eba as std::ffi::c_ushort,
            high: 0x1eba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ebc as std::ffi::c_ushort,
            high: 0x1ebc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ebe as std::ffi::c_ushort,
            high: 0x1ebe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec0 as std::ffi::c_ushort,
            high: 0x1ec0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec2 as std::ffi::c_ushort,
            high: 0x1ec2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec4 as std::ffi::c_ushort,
            high: 0x1ec4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec6 as std::ffi::c_ushort,
            high: 0x1ec6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ec8 as std::ffi::c_ushort,
            high: 0x1ec8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eca as std::ffi::c_ushort,
            high: 0x1eca as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ecc as std::ffi::c_ushort,
            high: 0x1ecc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ece as std::ffi::c_ushort,
            high: 0x1ece as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed0 as std::ffi::c_ushort,
            high: 0x1ed0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed2 as std::ffi::c_ushort,
            high: 0x1ed2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed4 as std::ffi::c_ushort,
            high: 0x1ed4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed6 as std::ffi::c_ushort,
            high: 0x1ed6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ed8 as std::ffi::c_ushort,
            high: 0x1ed8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eda as std::ffi::c_ushort,
            high: 0x1eda as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1edc as std::ffi::c_ushort,
            high: 0x1edc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ede as std::ffi::c_ushort,
            high: 0x1ede as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee0 as std::ffi::c_ushort,
            high: 0x1ee0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee2 as std::ffi::c_ushort,
            high: 0x1ee2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee4 as std::ffi::c_ushort,
            high: 0x1ee4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee6 as std::ffi::c_ushort,
            high: 0x1ee6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ee8 as std::ffi::c_ushort,
            high: 0x1ee8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eea as std::ffi::c_ushort,
            high: 0x1eea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eec as std::ffi::c_ushort,
            high: 0x1eec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1eee as std::ffi::c_ushort,
            high: 0x1eee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef0 as std::ffi::c_ushort,
            high: 0x1ef0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef2 as std::ffi::c_ushort,
            high: 0x1ef2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef4 as std::ffi::c_ushort,
            high: 0x1ef4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef6 as std::ffi::c_ushort,
            high: 0x1ef6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ef8 as std::ffi::c_ushort,
            high: 0x1ef8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f08 as std::ffi::c_ushort,
            high: 0x1f0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f18 as std::ffi::c_ushort,
            high: 0x1f1d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f28 as std::ffi::c_ushort,
            high: 0x1f2f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f38 as std::ffi::c_ushort,
            high: 0x1f3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f48 as std::ffi::c_ushort,
            high: 0x1f4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f59 as std::ffi::c_ushort,
            high: 0x1f59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5b as std::ffi::c_ushort,
            high: 0x1f5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5d as std::ffi::c_ushort,
            high: 0x1f5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f5f as std::ffi::c_ushort,
            high: 0x1f5f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f68 as std::ffi::c_ushort,
            high: 0x1f6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fb8 as std::ffi::c_ushort,
            high: 0x1fbb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fc8 as std::ffi::c_ushort,
            high: 0x1fcb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fd8 as std::ffi::c_ushort,
            high: 0x1fdb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fe8 as std::ffi::c_ushort,
            high: 0x1fec as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ff8 as std::ffi::c_ushort,
            high: 0x1ffb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2102 as std::ffi::c_ushort,
            high: 0x2102 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2107 as std::ffi::c_ushort,
            high: 0x2107 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x210b as std::ffi::c_ushort,
            high: 0x210d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2110 as std::ffi::c_ushort,
            high: 0x2112 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2115 as std::ffi::c_ushort,
            high: 0x2115 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2119 as std::ffi::c_ushort,
            high: 0x211d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2124 as std::ffi::c_ushort,
            high: 0x2124 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2126 as std::ffi::c_ushort,
            high: 0x2126 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2128 as std::ffi::c_ushort,
            high: 0x2128 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212a as std::ffi::c_ushort,
            high: 0x212d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2130 as std::ffi::c_ushort,
            high: 0x2131 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2133 as std::ffi::c_ushort,
            high: 0x2133 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213e as std::ffi::c_ushort,
            high: 0x213f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2145 as std::ffi::c_ushort,
            high: 0x2145 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff21 as std::ffi::c_ushort,
            high: 0xff3a as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "600:26"]
static mut xmlLuL: [xmlChLRange; 31] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10400 as std::ffi::c_uint,
            high: 0x10427 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d400 as std::ffi::c_uint,
            high: 0x1d419 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d434 as std::ffi::c_uint,
            high: 0x1d44d as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d468 as std::ffi::c_uint,
            high: 0x1d481 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d49c as std::ffi::c_uint,
            high: 0x1d49c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d49e as std::ffi::c_uint,
            high: 0x1d49f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a2 as std::ffi::c_uint,
            high: 0x1d4a2 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a5 as std::ffi::c_uint,
            high: 0x1d4a6 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4a9 as std::ffi::c_uint,
            high: 0x1d4ac as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4ae as std::ffi::c_uint,
            high: 0x1d4b5 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d4d0 as std::ffi::c_uint,
            high: 0x1d4e9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d504 as std::ffi::c_uint,
            high: 0x1d505 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d507 as std::ffi::c_uint,
            high: 0x1d50a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d50d as std::ffi::c_uint,
            high: 0x1d514 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d516 as std::ffi::c_uint,
            high: 0x1d51c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d538 as std::ffi::c_uint,
            high: 0x1d539 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d53b as std::ffi::c_uint,
            high: 0x1d53e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d540 as std::ffi::c_uint,
            high: 0x1d544 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d546 as std::ffi::c_uint,
            high: 0x1d546 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d54a as std::ffi::c_uint,
            high: 0x1d550 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d56c as std::ffi::c_uint,
            high: 0x1d585 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d5a0 as std::ffi::c_uint,
            high: 0x1d5b9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d5d4 as std::ffi::c_uint,
            high: 0x1d5ed as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d608 as std::ffi::c_uint,
            high: 0x1d621 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d63c as std::ffi::c_uint,
            high: 0x1d655 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d670 as std::ffi::c_uint,
            high: 0x1d689 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6a8 as std::ffi::c_uint,
            high: 0x1d6c0 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6e2 as std::ffi::c_uint,
            high: 0x1d6fa as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d71c as std::ffi::c_uint,
            high: 0x1d734 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d756 as std::ffi::c_uint,
            high: 0x1d76e as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d790 as std::ffi::c_uint,
            high: 0x1d7a8 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "611:24"]
static mut xmlLuG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 390 as std::ffi::c_int,
            nbLongRange: 31 as std::ffi::c_int,
            shortRange: xmlLuS.as_ptr(),
            longRange: xmlLuL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "613:26"]
static mut xmlMS: [xmlChSRange; 113] = [
    {
        let mut init = _xmlChSRange {
            low: 0x300 as std::ffi::c_ushort,
            high: 0x357 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x35d as std::ffi::c_ushort,
            high: 0x36f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x483 as std::ffi::c_ushort,
            high: 0x486 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x488 as std::ffi::c_ushort,
            high: 0x489 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x591 as std::ffi::c_ushort,
            high: 0x5a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5a3 as std::ffi::c_ushort,
            high: 0x5b9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5bb as std::ffi::c_ushort,
            high: 0x5bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5bf as std::ffi::c_ushort,
            high: 0x5bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c1 as std::ffi::c_ushort,
            high: 0x5c2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c4 as std::ffi::c_ushort,
            high: 0x5c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x610 as std::ffi::c_ushort,
            high: 0x615 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x64b as std::ffi::c_ushort,
            high: 0x658 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x670 as std::ffi::c_ushort,
            high: 0x670 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d6 as std::ffi::c_ushort,
            high: 0x6dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6de as std::ffi::c_ushort,
            high: 0x6e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e7 as std::ffi::c_ushort,
            high: 0x6e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ea as std::ffi::c_ushort,
            high: 0x6ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x711 as std::ffi::c_ushort,
            high: 0x711 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x730 as std::ffi::c_ushort,
            high: 0x74a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7a6 as std::ffi::c_ushort,
            high: 0x7b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x901 as std::ffi::c_ushort,
            high: 0x903 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93c as std::ffi::c_ushort,
            high: 0x93c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93e as std::ffi::c_ushort,
            high: 0x94d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x951 as std::ffi::c_ushort,
            high: 0x954 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x962 as std::ffi::c_ushort,
            high: 0x963 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x981 as std::ffi::c_ushort,
            high: 0x983 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9bc as std::ffi::c_ushort,
            high: 0x9bc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9be as std::ffi::c_ushort,
            high: 0x9c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9c7 as std::ffi::c_ushort,
            high: 0x9c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9cb as std::ffi::c_ushort,
            high: 0x9cd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9d7 as std::ffi::c_ushort,
            high: 0x9d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9e2 as std::ffi::c_ushort,
            high: 0x9e3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa01 as std::ffi::c_ushort,
            high: 0xa03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa3c as std::ffi::c_ushort,
            high: 0xa3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa3e as std::ffi::c_ushort,
            high: 0xa42 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa47 as std::ffi::c_ushort,
            high: 0xa48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa4b as std::ffi::c_ushort,
            high: 0xa4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa70 as std::ffi::c_ushort,
            high: 0xa71 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa81 as std::ffi::c_ushort,
            high: 0xa83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabc as std::ffi::c_ushort,
            high: 0xabc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabe as std::ffi::c_ushort,
            high: 0xac5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac7 as std::ffi::c_ushort,
            high: 0xac9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xacb as std::ffi::c_ushort,
            high: 0xacd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae2 as std::ffi::c_ushort,
            high: 0xae3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb01 as std::ffi::c_ushort,
            high: 0xb03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3c as std::ffi::c_ushort,
            high: 0xb3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3e as std::ffi::c_ushort,
            high: 0xb43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb47 as std::ffi::c_ushort,
            high: 0xb48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb4b as std::ffi::c_ushort,
            high: 0xb4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb56 as std::ffi::c_ushort,
            high: 0xb57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb82 as std::ffi::c_ushort,
            high: 0xb82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbbe as std::ffi::c_ushort,
            high: 0xbc2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc6 as std::ffi::c_ushort,
            high: 0xbc8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbca as std::ffi::c_ushort,
            high: 0xbcd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbd7 as std::ffi::c_ushort,
            high: 0xbd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc01 as std::ffi::c_ushort,
            high: 0xc03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc3e as std::ffi::c_ushort,
            high: 0xc44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc46 as std::ffi::c_ushort,
            high: 0xc48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc4a as std::ffi::c_ushort,
            high: 0xc4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc55 as std::ffi::c_ushort,
            high: 0xc56 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc82 as std::ffi::c_ushort,
            high: 0xc83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbc as std::ffi::c_ushort,
            high: 0xcbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbe as std::ffi::c_ushort,
            high: 0xcc4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcc6 as std::ffi::c_ushort,
            high: 0xcc8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcca as std::ffi::c_ushort,
            high: 0xccd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcd5 as std::ffi::c_ushort,
            high: 0xcd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd02 as std::ffi::c_ushort,
            high: 0xd03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd3e as std::ffi::c_ushort,
            high: 0xd43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd46 as std::ffi::c_ushort,
            high: 0xd48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd4a as std::ffi::c_ushort,
            high: 0xd4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd57 as std::ffi::c_ushort,
            high: 0xd57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd82 as std::ffi::c_ushort,
            high: 0xd83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdca as std::ffi::c_ushort,
            high: 0xdca as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdcf as std::ffi::c_ushort,
            high: 0xdd4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdd6 as std::ffi::c_ushort,
            high: 0xdd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdd8 as std::ffi::c_ushort,
            high: 0xddf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdf2 as std::ffi::c_ushort,
            high: 0xdf3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe31 as std::ffi::c_ushort,
            high: 0xe31 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe34 as std::ffi::c_ushort,
            high: 0xe3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe47 as std::ffi::c_ushort,
            high: 0xe4e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb1 as std::ffi::c_ushort,
            high: 0xeb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb4 as std::ffi::c_ushort,
            high: 0xeb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xebb as std::ffi::c_ushort,
            high: 0xebc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec8 as std::ffi::c_ushort,
            high: 0xecd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf18 as std::ffi::c_ushort,
            high: 0xf19 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf35 as std::ffi::c_ushort,
            high: 0xf35 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf37 as std::ffi::c_ushort,
            high: 0xf37 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf39 as std::ffi::c_ushort,
            high: 0xf39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3e as std::ffi::c_ushort,
            high: 0xf3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf71 as std::ffi::c_ushort,
            high: 0xf84 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf86 as std::ffi::c_ushort,
            high: 0xf87 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf90 as std::ffi::c_ushort,
            high: 0xf97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf99 as std::ffi::c_ushort,
            high: 0xfbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfc6 as std::ffi::c_ushort,
            high: 0xfc6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x102c as std::ffi::c_ushort,
            high: 0x1032 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1036 as std::ffi::c_ushort,
            high: 0x1039 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1056 as std::ffi::c_ushort,
            high: 0x1059 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1712 as std::ffi::c_ushort,
            high: 0x1714 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1732 as std::ffi::c_ushort,
            high: 0x1734 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1752 as std::ffi::c_ushort,
            high: 0x1753 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1772 as std::ffi::c_ushort,
            high: 0x1773 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b6 as std::ffi::c_ushort,
            high: 0x17d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17dd as std::ffi::c_ushort,
            high: 0x17dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x180b as std::ffi::c_ushort,
            high: 0x180d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x18a9 as std::ffi::c_ushort,
            high: 0x18a9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1920 as std::ffi::c_ushort,
            high: 0x192b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1930 as std::ffi::c_ushort,
            high: 0x193b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20d0 as std::ffi::c_ushort,
            high: 0x20ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x302a as std::ffi::c_ushort,
            high: 0x302f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3099 as std::ffi::c_ushort,
            high: 0x309a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1e as std::ffi::c_ushort,
            high: 0xfb1e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe00 as std::ffi::c_ushort,
            high: 0xfe0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe20 as std::ffi::c_ushort,
            high: 0xfe23 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "642:26"]
static mut xmlML: [xmlChLRange; 6] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d165 as std::ffi::c_uint,
            high: 0x1d169 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d16d as std::ffi::c_uint,
            high: 0x1d172 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d17b as std::ffi::c_uint,
            high: 0x1d182 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d185 as std::ffi::c_uint,
            high: 0x1d18b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d1aa as std::ffi::c_uint,
            high: 0x1d1ad as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0100 as std::ffi::c_uint,
            high: 0xe01ef as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "645:24"]
static mut xmlMG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 113 as std::ffi::c_int,
            nbLongRange: 6 as std::ffi::c_int,
            shortRange: xmlMS.as_ptr(),
            longRange: xmlML.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "647:26"]
static mut xmlMcS: [xmlChSRange; 55] = [
    {
        let mut init = _xmlChSRange {
            low: 0x903 as std::ffi::c_ushort,
            high: 0x903 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93e as std::ffi::c_ushort,
            high: 0x940 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x949 as std::ffi::c_ushort,
            high: 0x94c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x982 as std::ffi::c_ushort,
            high: 0x983 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9be as std::ffi::c_ushort,
            high: 0x9c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9c7 as std::ffi::c_ushort,
            high: 0x9c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9cb as std::ffi::c_ushort,
            high: 0x9cc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9d7 as std::ffi::c_ushort,
            high: 0x9d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa03 as std::ffi::c_ushort,
            high: 0xa03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa3e as std::ffi::c_ushort,
            high: 0xa40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa83 as std::ffi::c_ushort,
            high: 0xa83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabe as std::ffi::c_ushort,
            high: 0xac0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac9 as std::ffi::c_ushort,
            high: 0xac9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xacb as std::ffi::c_ushort,
            high: 0xacc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb02 as std::ffi::c_ushort,
            high: 0xb03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3e as std::ffi::c_ushort,
            high: 0xb3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb40 as std::ffi::c_ushort,
            high: 0xb40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb47 as std::ffi::c_ushort,
            high: 0xb48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb4b as std::ffi::c_ushort,
            high: 0xb4c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb57 as std::ffi::c_ushort,
            high: 0xb57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbbe as std::ffi::c_ushort,
            high: 0xbbf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc1 as std::ffi::c_ushort,
            high: 0xbc2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc6 as std::ffi::c_ushort,
            high: 0xbc8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbca as std::ffi::c_ushort,
            high: 0xbcc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbd7 as std::ffi::c_ushort,
            high: 0xbd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc01 as std::ffi::c_ushort,
            high: 0xc03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc41 as std::ffi::c_ushort,
            high: 0xc44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc82 as std::ffi::c_ushort,
            high: 0xc83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbe as std::ffi::c_ushort,
            high: 0xcbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcc0 as std::ffi::c_ushort,
            high: 0xcc4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcc7 as std::ffi::c_ushort,
            high: 0xcc8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcca as std::ffi::c_ushort,
            high: 0xccb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcd5 as std::ffi::c_ushort,
            high: 0xcd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd02 as std::ffi::c_ushort,
            high: 0xd03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd3e as std::ffi::c_ushort,
            high: 0xd40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd46 as std::ffi::c_ushort,
            high: 0xd48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd4a as std::ffi::c_ushort,
            high: 0xd4c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd57 as std::ffi::c_ushort,
            high: 0xd57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd82 as std::ffi::c_ushort,
            high: 0xd83 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdcf as std::ffi::c_ushort,
            high: 0xdd1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdd8 as std::ffi::c_ushort,
            high: 0xddf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdf2 as std::ffi::c_ushort,
            high: 0xdf3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3e as std::ffi::c_ushort,
            high: 0xf3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf7f as std::ffi::c_ushort,
            high: 0xf7f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x102c as std::ffi::c_ushort,
            high: 0x102c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1031 as std::ffi::c_ushort,
            high: 0x1031 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1038 as std::ffi::c_ushort,
            high: 0x1038 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1056 as std::ffi::c_ushort,
            high: 0x1057 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b6 as std::ffi::c_ushort,
            high: 0x17b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17be as std::ffi::c_ushort,
            high: 0x17c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17c7 as std::ffi::c_ushort,
            high: 0x17c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1923 as std::ffi::c_ushort,
            high: 0x1926 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1929 as std::ffi::c_ushort,
            high: 0x192b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1930 as std::ffi::c_ushort,
            high: 0x1931 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1933 as std::ffi::c_ushort,
            high: 0x1938 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "662:26"]
static mut xmlMcL: [xmlChLRange; 2] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d165 as std::ffi::c_uint,
            high: 0x1d166 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d16d as std::ffi::c_uint,
            high: 0x1d172 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "663:24"]
static mut xmlMcG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 55 as std::ffi::c_int,
            nbLongRange: 2 as std::ffi::c_int,
            shortRange: xmlMcS.as_ptr(),
            longRange: xmlMcL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "665:26"]
static mut xmlMnS: [xmlChSRange; 108] = [
    {
        let mut init = _xmlChSRange {
            low: 0x300 as std::ffi::c_ushort,
            high: 0x357 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x35d as std::ffi::c_ushort,
            high: 0x36f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x483 as std::ffi::c_ushort,
            high: 0x486 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x591 as std::ffi::c_ushort,
            high: 0x5a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5a3 as std::ffi::c_ushort,
            high: 0x5b9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5bb as std::ffi::c_ushort,
            high: 0x5bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5bf as std::ffi::c_ushort,
            high: 0x5bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c1 as std::ffi::c_ushort,
            high: 0x5c2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c4 as std::ffi::c_ushort,
            high: 0x5c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x610 as std::ffi::c_ushort,
            high: 0x615 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x64b as std::ffi::c_ushort,
            high: 0x658 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x670 as std::ffi::c_ushort,
            high: 0x670 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d6 as std::ffi::c_ushort,
            high: 0x6dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6df as std::ffi::c_ushort,
            high: 0x6e4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e7 as std::ffi::c_ushort,
            high: 0x6e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ea as std::ffi::c_ushort,
            high: 0x6ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x711 as std::ffi::c_ushort,
            high: 0x711 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x730 as std::ffi::c_ushort,
            high: 0x74a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7a6 as std::ffi::c_ushort,
            high: 0x7b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x901 as std::ffi::c_ushort,
            high: 0x902 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x93c as std::ffi::c_ushort,
            high: 0x93c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x941 as std::ffi::c_ushort,
            high: 0x948 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x94d as std::ffi::c_ushort,
            high: 0x94d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x951 as std::ffi::c_ushort,
            high: 0x954 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x962 as std::ffi::c_ushort,
            high: 0x963 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x981 as std::ffi::c_ushort,
            high: 0x981 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9bc as std::ffi::c_ushort,
            high: 0x9bc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9c1 as std::ffi::c_ushort,
            high: 0x9c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9cd as std::ffi::c_ushort,
            high: 0x9cd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9e2 as std::ffi::c_ushort,
            high: 0x9e3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa01 as std::ffi::c_ushort,
            high: 0xa02 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa3c as std::ffi::c_ushort,
            high: 0xa3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa41 as std::ffi::c_ushort,
            high: 0xa42 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa47 as std::ffi::c_ushort,
            high: 0xa48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa4b as std::ffi::c_ushort,
            high: 0xa4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa70 as std::ffi::c_ushort,
            high: 0xa71 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa81 as std::ffi::c_ushort,
            high: 0xa82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xabc as std::ffi::c_ushort,
            high: 0xabc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac1 as std::ffi::c_ushort,
            high: 0xac5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac7 as std::ffi::c_ushort,
            high: 0xac8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xacd as std::ffi::c_ushort,
            high: 0xacd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae2 as std::ffi::c_ushort,
            high: 0xae3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb01 as std::ffi::c_ushort,
            high: 0xb01 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3c as std::ffi::c_ushort,
            high: 0xb3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb3f as std::ffi::c_ushort,
            high: 0xb3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb41 as std::ffi::c_ushort,
            high: 0xb43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb4d as std::ffi::c_ushort,
            high: 0xb4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb56 as std::ffi::c_ushort,
            high: 0xb56 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb82 as std::ffi::c_ushort,
            high: 0xb82 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc0 as std::ffi::c_ushort,
            high: 0xbc0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbcd as std::ffi::c_ushort,
            high: 0xbcd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc3e as std::ffi::c_ushort,
            high: 0xc40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc46 as std::ffi::c_ushort,
            high: 0xc48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc4a as std::ffi::c_ushort,
            high: 0xc4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc55 as std::ffi::c_ushort,
            high: 0xc56 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbc as std::ffi::c_ushort,
            high: 0xcbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcbf as std::ffi::c_ushort,
            high: 0xcbf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xcc6 as std::ffi::c_ushort,
            high: 0xcc6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xccc as std::ffi::c_ushort,
            high: 0xccd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd41 as std::ffi::c_ushort,
            high: 0xd43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd4d as std::ffi::c_ushort,
            high: 0xd4d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdca as std::ffi::c_ushort,
            high: 0xdca as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdd2 as std::ffi::c_ushort,
            high: 0xdd4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdd6 as std::ffi::c_ushort,
            high: 0xdd6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe31 as std::ffi::c_ushort,
            high: 0xe31 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe34 as std::ffi::c_ushort,
            high: 0xe3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe47 as std::ffi::c_ushort,
            high: 0xe4e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb1 as std::ffi::c_ushort,
            high: 0xeb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb4 as std::ffi::c_ushort,
            high: 0xeb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xebb as std::ffi::c_ushort,
            high: 0xebc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xec8 as std::ffi::c_ushort,
            high: 0xecd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf18 as std::ffi::c_ushort,
            high: 0xf19 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf35 as std::ffi::c_ushort,
            high: 0xf35 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf37 as std::ffi::c_ushort,
            high: 0xf37 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf39 as std::ffi::c_ushort,
            high: 0xf39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf71 as std::ffi::c_ushort,
            high: 0xf7e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf80 as std::ffi::c_ushort,
            high: 0xf84 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf86 as std::ffi::c_ushort,
            high: 0xf87 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf90 as std::ffi::c_ushort,
            high: 0xf97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf99 as std::ffi::c_ushort,
            high: 0xfbc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfc6 as std::ffi::c_ushort,
            high: 0xfc6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x102d as std::ffi::c_ushort,
            high: 0x1030 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1032 as std::ffi::c_ushort,
            high: 0x1032 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1036 as std::ffi::c_ushort,
            high: 0x1037 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1039 as std::ffi::c_ushort,
            high: 0x1039 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1058 as std::ffi::c_ushort,
            high: 0x1059 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1712 as std::ffi::c_ushort,
            high: 0x1714 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1732 as std::ffi::c_ushort,
            high: 0x1734 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1752 as std::ffi::c_ushort,
            high: 0x1753 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1772 as std::ffi::c_ushort,
            high: 0x1773 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17b7 as std::ffi::c_ushort,
            high: 0x17bd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17c6 as std::ffi::c_ushort,
            high: 0x17c6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17c9 as std::ffi::c_ushort,
            high: 0x17d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17dd as std::ffi::c_ushort,
            high: 0x17dd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x180b as std::ffi::c_ushort,
            high: 0x180d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x18a9 as std::ffi::c_ushort,
            high: 0x18a9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1920 as std::ffi::c_ushort,
            high: 0x1922 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1927 as std::ffi::c_ushort,
            high: 0x1928 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1932 as std::ffi::c_ushort,
            high: 0x1932 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1939 as std::ffi::c_ushort,
            high: 0x193b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20d0 as std::ffi::c_ushort,
            high: 0x20dc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20e1 as std::ffi::c_ushort,
            high: 0x20e1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20e5 as std::ffi::c_ushort,
            high: 0x20ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x302a as std::ffi::c_ushort,
            high: 0x302f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3099 as std::ffi::c_ushort,
            high: 0x309a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1e as std::ffi::c_ushort,
            high: 0xfb1e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe00 as std::ffi::c_ushort,
            high: 0xfe0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe20 as std::ffi::c_ushort,
            high: 0xfe23 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "693:26"]
static mut xmlMnL: [xmlChLRange; 5] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d167 as std::ffi::c_uint,
            high: 0x1d169 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d17b as std::ffi::c_uint,
            high: 0x1d182 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d185 as std::ffi::c_uint,
            high: 0x1d18b as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d1aa as std::ffi::c_uint,
            high: 0x1d1ad as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0xe0100 as std::ffi::c_uint,
            high: 0xe01ef as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "695:24"]
static mut xmlMnG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 108 as std::ffi::c_int,
            nbLongRange: 5 as std::ffi::c_int,
            shortRange: xmlMnS.as_ptr(),
            longRange: xmlMnL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "697:26"]
static mut xmlNS: [xmlChSRange; 42] = [
    {
        let mut init = _xmlChSRange {
            low: 0x30 as std::ffi::c_ushort,
            high: 0x39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb2 as std::ffi::c_ushort,
            high: 0xb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9 as std::ffi::c_ushort,
            high: 0xb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc as std::ffi::c_ushort,
            high: 0xbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x660 as std::ffi::c_ushort,
            high: 0x669 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6f0 as std::ffi::c_ushort,
            high: 0x6f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x966 as std::ffi::c_ushort,
            high: 0x96f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9e6 as std::ffi::c_ushort,
            high: 0x9ef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f4 as std::ffi::c_ushort,
            high: 0x9f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa66 as std::ffi::c_ushort,
            high: 0xa6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae6 as std::ffi::c_ushort,
            high: 0xaef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb66 as std::ffi::c_ushort,
            high: 0xb6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbe7 as std::ffi::c_ushort,
            high: 0xbf2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc66 as std::ffi::c_ushort,
            high: 0xc6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xce6 as std::ffi::c_ushort,
            high: 0xcef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd66 as std::ffi::c_ushort,
            high: 0xd6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe50 as std::ffi::c_ushort,
            high: 0xe59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xed0 as std::ffi::c_ushort,
            high: 0xed9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf20 as std::ffi::c_ushort,
            high: 0xf33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1040 as std::ffi::c_ushort,
            high: 0x1049 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1369 as std::ffi::c_ushort,
            high: 0x137c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16ee as std::ffi::c_ushort,
            high: 0x16f0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17e0 as std::ffi::c_ushort,
            high: 0x17e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17f0 as std::ffi::c_ushort,
            high: 0x17f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1810 as std::ffi::c_ushort,
            high: 0x1819 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1946 as std::ffi::c_ushort,
            high: 0x194f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2070 as std::ffi::c_ushort,
            high: 0x2070 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2074 as std::ffi::c_ushort,
            high: 0x2079 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2080 as std::ffi::c_ushort,
            high: 0x2089 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2153 as std::ffi::c_ushort,
            high: 0x2183 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2460 as std::ffi::c_ushort,
            high: 0x249b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x24ea as std::ffi::c_ushort,
            high: 0x24ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2776 as std::ffi::c_ushort,
            high: 0x2793 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3007 as std::ffi::c_ushort,
            high: 0x3007 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3021 as std::ffi::c_ushort,
            high: 0x3029 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3038 as std::ffi::c_ushort,
            high: 0x303a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3192 as std::ffi::c_ushort,
            high: 0x3195 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3220 as std::ffi::c_ushort,
            high: 0x3229 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3251 as std::ffi::c_ushort,
            high: 0x325f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3280 as std::ffi::c_ushort,
            high: 0x3289 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x32b1 as std::ffi::c_ushort,
            high: 0x32bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff10 as std::ffi::c_ushort,
            high: 0xff19 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "708:26"]
static mut xmlNL: [xmlChLRange; 5] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10107 as std::ffi::c_uint,
            high: 0x10133 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10320 as std::ffi::c_uint,
            high: 0x10323 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1034a as std::ffi::c_uint,
            high: 0x1034a as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x104a0 as std::ffi::c_uint,
            high: 0x104a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7ce as std::ffi::c_uint,
            high: 0x1d7ff as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "710:24"]
static mut xmlNG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 42 as std::ffi::c_int,
            nbLongRange: 5 as std::ffi::c_int,
            shortRange: xmlNS.as_ptr(),
            longRange: xmlNL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "712:26"]
static mut xmlNdS: [xmlChSRange; 21] = [
    {
        let mut init = _xmlChSRange {
            low: 0x30 as std::ffi::c_ushort,
            high: 0x39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x660 as std::ffi::c_ushort,
            high: 0x669 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6f0 as std::ffi::c_ushort,
            high: 0x6f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x966 as std::ffi::c_ushort,
            high: 0x96f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9e6 as std::ffi::c_ushort,
            high: 0x9ef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa66 as std::ffi::c_ushort,
            high: 0xa6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae6 as std::ffi::c_ushort,
            high: 0xaef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb66 as std::ffi::c_ushort,
            high: 0xb6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbe7 as std::ffi::c_ushort,
            high: 0xbef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xc66 as std::ffi::c_ushort,
            high: 0xc6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xce6 as std::ffi::c_ushort,
            high: 0xcef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd66 as std::ffi::c_ushort,
            high: 0xd6f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe50 as std::ffi::c_ushort,
            high: 0xe59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xed0 as std::ffi::c_ushort,
            high: 0xed9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf20 as std::ffi::c_ushort,
            high: 0xf29 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1040 as std::ffi::c_ushort,
            high: 0x1049 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1369 as std::ffi::c_ushort,
            high: 0x1371 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17e0 as std::ffi::c_ushort,
            high: 0x17e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1810 as std::ffi::c_ushort,
            high: 0x1819 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1946 as std::ffi::c_ushort,
            high: 0x194f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff10 as std::ffi::c_ushort,
            high: 0xff19 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "718:26"]
static mut xmlNdL: [xmlChLRange; 2] = [
    {
        let mut init = _xmlChLRange {
            low: 0x104a0 as std::ffi::c_uint,
            high: 0x104a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7ce as std::ffi::c_uint,
            high: 0x1d7ff as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "719:24"]
static mut xmlNdG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 21 as std::ffi::c_int,
            nbLongRange: 2 as std::ffi::c_int,
            shortRange: xmlNdS.as_ptr(),
            longRange: xmlNdL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "721:26"]
static mut xmlNoS: [xmlChSRange; 20] = [
    {
        let mut init = _xmlChSRange {
            low: 0xb2 as std::ffi::c_ushort,
            high: 0xb3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb9 as std::ffi::c_ushort,
            high: 0xb9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbc as std::ffi::c_ushort,
            high: 0xbe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f4 as std::ffi::c_ushort,
            high: 0x9f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf0 as std::ffi::c_ushort,
            high: 0xbf2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf2a as std::ffi::c_ushort,
            high: 0xf33 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1372 as std::ffi::c_ushort,
            high: 0x137c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17f0 as std::ffi::c_ushort,
            high: 0x17f9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2070 as std::ffi::c_ushort,
            high: 0x2070 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2074 as std::ffi::c_ushort,
            high: 0x2079 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2080 as std::ffi::c_ushort,
            high: 0x2089 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2153 as std::ffi::c_ushort,
            high: 0x215f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2460 as std::ffi::c_ushort,
            high: 0x249b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x24ea as std::ffi::c_ushort,
            high: 0x24ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2776 as std::ffi::c_ushort,
            high: 0x2793 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3192 as std::ffi::c_ushort,
            high: 0x3195 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3220 as std::ffi::c_ushort,
            high: 0x3229 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3251 as std::ffi::c_ushort,
            high: 0x325f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3280 as std::ffi::c_ushort,
            high: 0x3289 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x32b1 as std::ffi::c_ushort,
            high: 0x32bf as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "727:26"]
static mut xmlNoL: [xmlChLRange; 2] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10107 as std::ffi::c_uint,
            high: 0x10133 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10320 as std::ffi::c_uint,
            high: 0x10323 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "728:24"]
static mut xmlNoG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 20 as std::ffi::c_int,
            nbLongRange: 2 as std::ffi::c_int,
            shortRange: xmlNoS.as_ptr(),
            longRange: xmlNoL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "730:26"]
static mut xmlPS: [xmlChSRange; 84] = [
    {
        let mut init = _xmlChSRange {
            low: 0x21 as std::ffi::c_ushort,
            high: 0x23 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25 as std::ffi::c_ushort,
            high: 0x2a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c as std::ffi::c_ushort,
            high: 0x2f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3a as std::ffi::c_ushort,
            high: 0x3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f as std::ffi::c_ushort,
            high: 0x40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5b as std::ffi::c_ushort,
            high: 0x5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5f as std::ffi::c_ushort,
            high: 0x5f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7b as std::ffi::c_ushort,
            high: 0x7b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7d as std::ffi::c_ushort,
            high: 0x7d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa1 as std::ffi::c_ushort,
            high: 0xa1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xab as std::ffi::c_ushort,
            high: 0xab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb7 as std::ffi::c_ushort,
            high: 0xb7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbb as std::ffi::c_ushort,
            high: 0xbb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf as std::ffi::c_ushort,
            high: 0xbf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x37e as std::ffi::c_ushort,
            high: 0x37e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x387 as std::ffi::c_ushort,
            high: 0x387 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x55a as std::ffi::c_ushort,
            high: 0x55f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x589 as std::ffi::c_ushort,
            high: 0x58a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5be as std::ffi::c_ushort,
            high: 0x5be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c0 as std::ffi::c_ushort,
            high: 0x5c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c3 as std::ffi::c_ushort,
            high: 0x5c3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5f3 as std::ffi::c_ushort,
            high: 0x5f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60c as std::ffi::c_ushort,
            high: 0x60d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x61b as std::ffi::c_ushort,
            high: 0x61b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x61f as std::ffi::c_ushort,
            high: 0x61f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x66a as std::ffi::c_ushort,
            high: 0x66d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d4 as std::ffi::c_ushort,
            high: 0x6d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x700 as std::ffi::c_ushort,
            high: 0x70d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x964 as std::ffi::c_ushort,
            high: 0x965 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x970 as std::ffi::c_ushort,
            high: 0x970 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdf4 as std::ffi::c_ushort,
            high: 0xdf4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe4f as std::ffi::c_ushort,
            high: 0xe4f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe5a as std::ffi::c_ushort,
            high: 0xe5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf04 as std::ffi::c_ushort,
            high: 0xf12 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3a as std::ffi::c_ushort,
            high: 0xf3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf85 as std::ffi::c_ushort,
            high: 0xf85 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x104a as std::ffi::c_ushort,
            high: 0x104f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10fb as std::ffi::c_ushort,
            high: 0x10fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1361 as std::ffi::c_ushort,
            high: 0x1368 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x166d as std::ffi::c_ushort,
            high: 0x166e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x169b as std::ffi::c_ushort,
            high: 0x169c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16eb as std::ffi::c_ushort,
            high: 0x16ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1735 as std::ffi::c_ushort,
            high: 0x1736 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d4 as std::ffi::c_ushort,
            high: 0x17d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d8 as std::ffi::c_ushort,
            high: 0x17da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1800 as std::ffi::c_ushort,
            high: 0x180a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1944 as std::ffi::c_ushort,
            high: 0x1945 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2010 as std::ffi::c_ushort,
            high: 0x2027 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2030 as std::ffi::c_ushort,
            high: 0x2043 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2045 as std::ffi::c_ushort,
            high: 0x2051 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2053 as std::ffi::c_ushort,
            high: 0x2054 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2057 as std::ffi::c_ushort,
            high: 0x2057 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207d as std::ffi::c_ushort,
            high: 0x207e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208d as std::ffi::c_ushort,
            high: 0x208e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2329 as std::ffi::c_ushort,
            high: 0x232a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b4 as std::ffi::c_ushort,
            high: 0x23b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2768 as std::ffi::c_ushort,
            high: 0x2775 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27e6 as std::ffi::c_ushort,
            high: 0x27eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2983 as std::ffi::c_ushort,
            high: 0x2998 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29d8 as std::ffi::c_ushort,
            high: 0x29db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29fc as std::ffi::c_ushort,
            high: 0x29fd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3001 as std::ffi::c_ushort,
            high: 0x3003 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3008 as std::ffi::c_ushort,
            high: 0x3011 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3014 as std::ffi::c_ushort,
            high: 0x301f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3030 as std::ffi::c_ushort,
            high: 0x3030 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303d as std::ffi::c_ushort,
            high: 0x303d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30a0 as std::ffi::c_ushort,
            high: 0x30a0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30fb as std::ffi::c_ushort,
            high: 0x30fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd3e as std::ffi::c_ushort,
            high: 0xfd3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe30 as std::ffi::c_ushort,
            high: 0xfe52 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe54 as std::ffi::c_ushort,
            high: 0xfe61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe63 as std::ffi::c_ushort,
            high: 0xfe63 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe68 as std::ffi::c_ushort,
            high: 0xfe68 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe6a as std::ffi::c_ushort,
            high: 0xfe6b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff01 as std::ffi::c_ushort,
            high: 0xff03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff05 as std::ffi::c_ushort,
            high: 0xff0a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0c as std::ffi::c_ushort,
            high: 0xff0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1a as std::ffi::c_ushort,
            high: 0xff1b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1f as std::ffi::c_ushort,
            high: 0xff20 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3b as std::ffi::c_ushort,
            high: 0xff3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3f as std::ffi::c_ushort,
            high: 0xff3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5b as std::ffi::c_ushort,
            high: 0xff5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5d as std::ffi::c_ushort,
            high: 0xff5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5f as std::ffi::c_ushort,
            high: 0xff65 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "751:26"]
static mut xmlPL: [xmlChLRange; 2] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10100 as std::ffi::c_uint,
            high: 0x10101 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1039f as std::ffi::c_uint,
            high: 0x1039f as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "752:24"]
static mut xmlPG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 84 as std::ffi::c_int,
            nbLongRange: 2 as std::ffi::c_int,
            shortRange: xmlPS.as_ptr(),
            longRange: xmlPL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "754:26"]
static mut xmlPdS: [xmlChSRange; 11] = [
    {
        let mut init = _xmlChSRange {
            low: 0x2d as std::ffi::c_ushort,
            high: 0x2d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x58a as std::ffi::c_ushort,
            high: 0x58a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1806 as std::ffi::c_ushort,
            high: 0x1806 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2010 as std::ffi::c_ushort,
            high: 0x2015 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x301c as std::ffi::c_ushort,
            high: 0x301c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3030 as std::ffi::c_ushort,
            high: 0x3030 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x30a0 as std::ffi::c_ushort,
            high: 0x30a0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe31 as std::ffi::c_ushort,
            high: 0xfe32 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe58 as std::ffi::c_ushort,
            high: 0xfe58 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe63 as std::ffi::c_ushort,
            high: 0xfe63 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0d as std::ffi::c_ushort,
            high: 0xff0d as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "758:24"]
static mut xmlPdG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 11 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlPdS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "760:26"]
static mut xmlPeS: [xmlChSRange; 63] = [
    {
        let mut init = _xmlChSRange {
            low: 0x29 as std::ffi::c_ushort,
            high: 0x29 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5d as std::ffi::c_ushort,
            high: 0x5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7d as std::ffi::c_ushort,
            high: 0x7d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3b as std::ffi::c_ushort,
            high: 0xf3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3d as std::ffi::c_ushort,
            high: 0xf3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x169c as std::ffi::c_ushort,
            high: 0x169c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2046 as std::ffi::c_ushort,
            high: 0x2046 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207e as std::ffi::c_ushort,
            high: 0x207e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208e as std::ffi::c_ushort,
            high: 0x208e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x232a as std::ffi::c_ushort,
            high: 0x232a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b5 as std::ffi::c_ushort,
            high: 0x23b5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2769 as std::ffi::c_ushort,
            high: 0x2769 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276b as std::ffi::c_ushort,
            high: 0x276b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276d as std::ffi::c_ushort,
            high: 0x276d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276f as std::ffi::c_ushort,
            high: 0x276f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2771 as std::ffi::c_ushort,
            high: 0x2771 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2773 as std::ffi::c_ushort,
            high: 0x2773 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2775 as std::ffi::c_ushort,
            high: 0x2775 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27e7 as std::ffi::c_ushort,
            high: 0x27e7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27e9 as std::ffi::c_ushort,
            high: 0x27e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27eb as std::ffi::c_ushort,
            high: 0x27eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2984 as std::ffi::c_ushort,
            high: 0x2984 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2986 as std::ffi::c_ushort,
            high: 0x2986 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2988 as std::ffi::c_ushort,
            high: 0x2988 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298a as std::ffi::c_ushort,
            high: 0x298a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298c as std::ffi::c_ushort,
            high: 0x298c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298e as std::ffi::c_ushort,
            high: 0x298e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2990 as std::ffi::c_ushort,
            high: 0x2990 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2992 as std::ffi::c_ushort,
            high: 0x2992 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2994 as std::ffi::c_ushort,
            high: 0x2994 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2996 as std::ffi::c_ushort,
            high: 0x2996 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2998 as std::ffi::c_ushort,
            high: 0x2998 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29d9 as std::ffi::c_ushort,
            high: 0x29d9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29db as std::ffi::c_ushort,
            high: 0x29db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29fd as std::ffi::c_ushort,
            high: 0x29fd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3009 as std::ffi::c_ushort,
            high: 0x3009 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300b as std::ffi::c_ushort,
            high: 0x300b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300d as std::ffi::c_ushort,
            high: 0x300d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300f as std::ffi::c_ushort,
            high: 0x300f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3011 as std::ffi::c_ushort,
            high: 0x3011 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3015 as std::ffi::c_ushort,
            high: 0x3015 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3017 as std::ffi::c_ushort,
            high: 0x3017 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3019 as std::ffi::c_ushort,
            high: 0x3019 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x301b as std::ffi::c_ushort,
            high: 0x301b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x301e as std::ffi::c_ushort,
            high: 0x301f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd3f as std::ffi::c_ushort,
            high: 0xfd3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe36 as std::ffi::c_ushort,
            high: 0xfe36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe38 as std::ffi::c_ushort,
            high: 0xfe38 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3a as std::ffi::c_ushort,
            high: 0xfe3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3c as std::ffi::c_ushort,
            high: 0xfe3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3e as std::ffi::c_ushort,
            high: 0xfe3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe40 as std::ffi::c_ushort,
            high: 0xfe40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe42 as std::ffi::c_ushort,
            high: 0xfe42 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe44 as std::ffi::c_ushort,
            high: 0xfe44 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe48 as std::ffi::c_ushort,
            high: 0xfe48 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5a as std::ffi::c_ushort,
            high: 0xfe5a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5c as std::ffi::c_ushort,
            high: 0xfe5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5e as std::ffi::c_ushort,
            high: 0xfe5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff09 as std::ffi::c_ushort,
            high: 0xff09 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3d as std::ffi::c_ushort,
            high: 0xff3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5d as std::ffi::c_ushort,
            high: 0xff5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff60 as std::ffi::c_ushort,
            high: 0xff60 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff63 as std::ffi::c_ushort,
            high: 0xff63 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "777:24"]
static mut xmlPeG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 63 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlPeS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "779:26"]
static mut xmlPoS: [xmlChSRange; 72] = [
    {
        let mut init = _xmlChSRange {
            low: 0x21 as std::ffi::c_ushort,
            high: 0x23 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25 as std::ffi::c_ushort,
            high: 0x27 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2a as std::ffi::c_ushort,
            high: 0x2a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c as std::ffi::c_ushort,
            high: 0x2c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e as std::ffi::c_ushort,
            high: 0x2f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3a as std::ffi::c_ushort,
            high: 0x3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f as std::ffi::c_ushort,
            high: 0x40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c as std::ffi::c_ushort,
            high: 0x5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa1 as std::ffi::c_ushort,
            high: 0xa1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb7 as std::ffi::c_ushort,
            high: 0xb7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf as std::ffi::c_ushort,
            high: 0xbf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x37e as std::ffi::c_ushort,
            high: 0x37e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x387 as std::ffi::c_ushort,
            high: 0x387 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x55a as std::ffi::c_ushort,
            high: 0x55f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x589 as std::ffi::c_ushort,
            high: 0x589 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5be as std::ffi::c_ushort,
            high: 0x5be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c0 as std::ffi::c_ushort,
            high: 0x5c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5c3 as std::ffi::c_ushort,
            high: 0x5c3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5f3 as std::ffi::c_ushort,
            high: 0x5f4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60c as std::ffi::c_ushort,
            high: 0x60d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x61b as std::ffi::c_ushort,
            high: 0x61b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x61f as std::ffi::c_ushort,
            high: 0x61f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x66a as std::ffi::c_ushort,
            high: 0x66d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d4 as std::ffi::c_ushort,
            high: 0x6d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x700 as std::ffi::c_ushort,
            high: 0x70d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x964 as std::ffi::c_ushort,
            high: 0x965 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x970 as std::ffi::c_ushort,
            high: 0x970 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xdf4 as std::ffi::c_ushort,
            high: 0xdf4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe4f as std::ffi::c_ushort,
            high: 0xe4f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe5a as std::ffi::c_ushort,
            high: 0xe5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf04 as std::ffi::c_ushort,
            high: 0xf12 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf85 as std::ffi::c_ushort,
            high: 0xf85 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x104a as std::ffi::c_ushort,
            high: 0x104f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x10fb as std::ffi::c_ushort,
            high: 0x10fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1361 as std::ffi::c_ushort,
            high: 0x1368 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x166d as std::ffi::c_ushort,
            high: 0x166e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x16eb as std::ffi::c_ushort,
            high: 0x16ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1735 as std::ffi::c_ushort,
            high: 0x1736 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d4 as std::ffi::c_ushort,
            high: 0x17d6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17d8 as std::ffi::c_ushort,
            high: 0x17da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1800 as std::ffi::c_ushort,
            high: 0x1805 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1807 as std::ffi::c_ushort,
            high: 0x180a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1944 as std::ffi::c_ushort,
            high: 0x1945 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2016 as std::ffi::c_ushort,
            high: 0x2017 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2020 as std::ffi::c_ushort,
            high: 0x2027 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2030 as std::ffi::c_ushort,
            high: 0x2038 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x203b as std::ffi::c_ushort,
            high: 0x203e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2041 as std::ffi::c_ushort,
            high: 0x2043 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2047 as std::ffi::c_ushort,
            high: 0x2051 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2053 as std::ffi::c_ushort,
            high: 0x2053 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2057 as std::ffi::c_ushort,
            high: 0x2057 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b6 as std::ffi::c_ushort,
            high: 0x23b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3001 as std::ffi::c_ushort,
            high: 0x3003 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303d as std::ffi::c_ushort,
            high: 0x303d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe30 as std::ffi::c_ushort,
            high: 0xfe30 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe45 as std::ffi::c_ushort,
            high: 0xfe46 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe49 as std::ffi::c_ushort,
            high: 0xfe4c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe50 as std::ffi::c_ushort,
            high: 0xfe52 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe54 as std::ffi::c_ushort,
            high: 0xfe57 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5f as std::ffi::c_ushort,
            high: 0xfe61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe68 as std::ffi::c_ushort,
            high: 0xfe68 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe6a as std::ffi::c_ushort,
            high: 0xfe6b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff01 as std::ffi::c_ushort,
            high: 0xff03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff05 as std::ffi::c_ushort,
            high: 0xff07 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0a as std::ffi::c_ushort,
            high: 0xff0a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0c as std::ffi::c_ushort,
            high: 0xff0c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0e as std::ffi::c_ushort,
            high: 0xff0f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1a as std::ffi::c_ushort,
            high: 0xff1b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1f as std::ffi::c_ushort,
            high: 0xff20 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3c as std::ffi::c_ushort,
            high: 0xff3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff61 as std::ffi::c_ushort,
            high: 0xff61 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff64 as std::ffi::c_ushort,
            high: 0xff64 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "797:26"]
static mut xmlPoL: [xmlChLRange; 2] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10100 as std::ffi::c_uint,
            high: 0x10101 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1039f as std::ffi::c_uint,
            high: 0x1039f as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "798:24"]
static mut xmlPoG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 72 as std::ffi::c_int,
            nbLongRange: 2 as std::ffi::c_int,
            shortRange: xmlPoS.as_ptr(),
            longRange: xmlPoL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "800:26"]
static mut xmlPsS: [xmlChSRange; 65] = [
    {
        let mut init = _xmlChSRange {
            low: 0x28 as std::ffi::c_ushort,
            high: 0x28 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5b as std::ffi::c_ushort,
            high: 0x5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7b as std::ffi::c_ushort,
            high: 0x7b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3a as std::ffi::c_ushort,
            high: 0xf3a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3c as std::ffi::c_ushort,
            high: 0xf3c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x169b as std::ffi::c_ushort,
            high: 0x169b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x201a as std::ffi::c_ushort,
            high: 0x201a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x201e as std::ffi::c_ushort,
            high: 0x201e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2045 as std::ffi::c_ushort,
            high: 0x2045 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207d as std::ffi::c_ushort,
            high: 0x207d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208d as std::ffi::c_ushort,
            high: 0x208d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2329 as std::ffi::c_ushort,
            high: 0x2329 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b4 as std::ffi::c_ushort,
            high: 0x23b4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2768 as std::ffi::c_ushort,
            high: 0x2768 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276a as std::ffi::c_ushort,
            high: 0x276a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276c as std::ffi::c_ushort,
            high: 0x276c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x276e as std::ffi::c_ushort,
            high: 0x276e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2770 as std::ffi::c_ushort,
            high: 0x2770 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2772 as std::ffi::c_ushort,
            high: 0x2772 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2774 as std::ffi::c_ushort,
            high: 0x2774 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27e6 as std::ffi::c_ushort,
            high: 0x27e6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27e8 as std::ffi::c_ushort,
            high: 0x27e8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27ea as std::ffi::c_ushort,
            high: 0x27ea as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2983 as std::ffi::c_ushort,
            high: 0x2983 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2985 as std::ffi::c_ushort,
            high: 0x2985 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2987 as std::ffi::c_ushort,
            high: 0x2987 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2989 as std::ffi::c_ushort,
            high: 0x2989 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298b as std::ffi::c_ushort,
            high: 0x298b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298d as std::ffi::c_ushort,
            high: 0x298d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x298f as std::ffi::c_ushort,
            high: 0x298f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2991 as std::ffi::c_ushort,
            high: 0x2991 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2993 as std::ffi::c_ushort,
            high: 0x2993 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2995 as std::ffi::c_ushort,
            high: 0x2995 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2997 as std::ffi::c_ushort,
            high: 0x2997 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29d8 as std::ffi::c_ushort,
            high: 0x29d8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29da as std::ffi::c_ushort,
            high: 0x29da as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29fc as std::ffi::c_ushort,
            high: 0x29fc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3008 as std::ffi::c_ushort,
            high: 0x3008 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300a as std::ffi::c_ushort,
            high: 0x300a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300c as std::ffi::c_ushort,
            high: 0x300c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x300e as std::ffi::c_ushort,
            high: 0x300e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3010 as std::ffi::c_ushort,
            high: 0x3010 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3014 as std::ffi::c_ushort,
            high: 0x3014 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3016 as std::ffi::c_ushort,
            high: 0x3016 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3018 as std::ffi::c_ushort,
            high: 0x3018 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x301a as std::ffi::c_ushort,
            high: 0x301a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x301d as std::ffi::c_ushort,
            high: 0x301d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfd3e as std::ffi::c_ushort,
            high: 0xfd3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe35 as std::ffi::c_ushort,
            high: 0xfe35 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe37 as std::ffi::c_ushort,
            high: 0xfe37 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe39 as std::ffi::c_ushort,
            high: 0xfe39 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3b as std::ffi::c_ushort,
            high: 0xfe3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3d as std::ffi::c_ushort,
            high: 0xfe3d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe3f as std::ffi::c_ushort,
            high: 0xfe3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe41 as std::ffi::c_ushort,
            high: 0xfe41 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe43 as std::ffi::c_ushort,
            high: 0xfe43 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe47 as std::ffi::c_ushort,
            high: 0xfe47 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe59 as std::ffi::c_ushort,
            high: 0xfe59 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5b as std::ffi::c_ushort,
            high: 0xfe5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe5d as std::ffi::c_ushort,
            high: 0xfe5d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff08 as std::ffi::c_ushort,
            high: 0xff08 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3b as std::ffi::c_ushort,
            high: 0xff3b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5b as std::ffi::c_ushort,
            high: 0xff5b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5f as std::ffi::c_ushort,
            high: 0xff5f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff62 as std::ffi::c_ushort,
            high: 0xff62 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "817:24"]
static mut xmlPsG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 65 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlPsS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "819:26"]
static mut xmlSS: [xmlChSRange; 133] = [
    {
        let mut init = _xmlChSRange {
            low: 0x24 as std::ffi::c_ushort,
            high: 0x24 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2b as std::ffi::c_ushort,
            high: 0x2b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3c as std::ffi::c_ushort,
            high: 0x3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x5e as std::ffi::c_ushort,
            high: 0x5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60 as std::ffi::c_ushort,
            high: 0x60 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7c as std::ffi::c_ushort,
            high: 0x7c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7e as std::ffi::c_ushort,
            high: 0x7e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa2 as std::ffi::c_ushort,
            high: 0xa9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac as std::ffi::c_ushort,
            high: 0xac as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae as std::ffi::c_ushort,
            high: 0xb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb4 as std::ffi::c_ushort,
            high: 0xb4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb6 as std::ffi::c_ushort,
            high: 0xb6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb8 as std::ffi::c_ushort,
            high: 0xb8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd7 as std::ffi::c_ushort,
            high: 0xd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf7 as std::ffi::c_ushort,
            high: 0xf7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c2 as std::ffi::c_ushort,
            high: 0x2c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2d2 as std::ffi::c_ushort,
            high: 0x2df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e5 as std::ffi::c_ushort,
            high: 0x2ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ef as std::ffi::c_ushort,
            high: 0x2ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x374 as std::ffi::c_ushort,
            high: 0x375 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x384 as std::ffi::c_ushort,
            high: 0x385 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f6 as std::ffi::c_ushort,
            high: 0x3f6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x482 as std::ffi::c_ushort,
            high: 0x482 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60e as std::ffi::c_ushort,
            high: 0x60f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e9 as std::ffi::c_ushort,
            high: 0x6e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6fd as std::ffi::c_ushort,
            high: 0x6fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f2 as std::ffi::c_ushort,
            high: 0x9f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9fa as std::ffi::c_ushort,
            high: 0x9fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaf1 as std::ffi::c_ushort,
            high: 0xaf1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb70 as std::ffi::c_ushort,
            high: 0xb70 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf3 as std::ffi::c_ushort,
            high: 0xbfa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe3f as std::ffi::c_ushort,
            high: 0xe3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf01 as std::ffi::c_ushort,
            high: 0xf03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf13 as std::ffi::c_ushort,
            high: 0xf17 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf1a as std::ffi::c_ushort,
            high: 0xf1f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf34 as std::ffi::c_ushort,
            high: 0xf34 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf36 as std::ffi::c_ushort,
            high: 0xf36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf38 as std::ffi::c_ushort,
            high: 0xf38 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfbe as std::ffi::c_ushort,
            high: 0xfc5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfc7 as std::ffi::c_ushort,
            high: 0xfcc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfcf as std::ffi::c_ushort,
            high: 0xfcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17db as std::ffi::c_ushort,
            high: 0x17db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1940 as std::ffi::c_ushort,
            high: 0x1940 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x19e0 as std::ffi::c_ushort,
            high: 0x19ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbd as std::ffi::c_ushort,
            high: 0x1fbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbf as std::ffi::c_ushort,
            high: 0x1fc1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fcd as std::ffi::c_ushort,
            high: 0x1fcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fdd as std::ffi::c_ushort,
            high: 0x1fdf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fed as std::ffi::c_ushort,
            high: 0x1fef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ffd as std::ffi::c_ushort,
            high: 0x1ffe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2044 as std::ffi::c_ushort,
            high: 0x2044 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2052 as std::ffi::c_ushort,
            high: 0x2052 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207a as std::ffi::c_ushort,
            high: 0x207c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208a as std::ffi::c_ushort,
            high: 0x208c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20a0 as std::ffi::c_ushort,
            high: 0x20b1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2100 as std::ffi::c_ushort,
            high: 0x2101 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2103 as std::ffi::c_ushort,
            high: 0x2106 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2108 as std::ffi::c_ushort,
            high: 0x2109 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2114 as std::ffi::c_ushort,
            high: 0x2114 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2116 as std::ffi::c_ushort,
            high: 0x2118 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x211e as std::ffi::c_ushort,
            high: 0x2123 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2125 as std::ffi::c_ushort,
            high: 0x2125 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2127 as std::ffi::c_ushort,
            high: 0x2127 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2129 as std::ffi::c_ushort,
            high: 0x2129 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212e as std::ffi::c_ushort,
            high: 0x212e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2132 as std::ffi::c_ushort,
            high: 0x2132 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213a as std::ffi::c_ushort,
            high: 0x213b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2140 as std::ffi::c_ushort,
            high: 0x2144 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x214a as std::ffi::c_ushort,
            high: 0x214b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2190 as std::ffi::c_ushort,
            high: 0x2328 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x232b as std::ffi::c_ushort,
            high: 0x23b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b7 as std::ffi::c_ushort,
            high: 0x23d0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2400 as std::ffi::c_ushort,
            high: 0x2426 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2440 as std::ffi::c_ushort,
            high: 0x244a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x249c as std::ffi::c_ushort,
            high: 0x24e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2500 as std::ffi::c_ushort,
            high: 0x2617 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2619 as std::ffi::c_ushort,
            high: 0x267d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2680 as std::ffi::c_ushort,
            high: 0x2691 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x26a0 as std::ffi::c_ushort,
            high: 0x26a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2701 as std::ffi::c_ushort,
            high: 0x2704 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2706 as std::ffi::c_ushort,
            high: 0x2709 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x270c as std::ffi::c_ushort,
            high: 0x2727 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2729 as std::ffi::c_ushort,
            high: 0x274b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x274d as std::ffi::c_ushort,
            high: 0x274d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x274f as std::ffi::c_ushort,
            high: 0x2752 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2756 as std::ffi::c_ushort,
            high: 0x2756 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2758 as std::ffi::c_ushort,
            high: 0x275e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2761 as std::ffi::c_ushort,
            high: 0x2767 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2794 as std::ffi::c_ushort,
            high: 0x2794 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2798 as std::ffi::c_ushort,
            high: 0x27af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27b1 as std::ffi::c_ushort,
            high: 0x27be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27d0 as std::ffi::c_ushort,
            high: 0x27e5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27f0 as std::ffi::c_ushort,
            high: 0x2982 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2999 as std::ffi::c_ushort,
            high: 0x29d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29dc as std::ffi::c_ushort,
            high: 0x29fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29fe as std::ffi::c_ushort,
            high: 0x2b0d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e80 as std::ffi::c_ushort,
            high: 0x2e99 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e9b as std::ffi::c_ushort,
            high: 0x2ef3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2f00 as std::ffi::c_ushort,
            high: 0x2fd5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ff0 as std::ffi::c_ushort,
            high: 0x2ffb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3004 as std::ffi::c_ushort,
            high: 0x3004 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3012 as std::ffi::c_ushort,
            high: 0x3013 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3020 as std::ffi::c_ushort,
            high: 0x3020 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3036 as std::ffi::c_ushort,
            high: 0x3037 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303e as std::ffi::c_ushort,
            high: 0x303f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309b as std::ffi::c_ushort,
            high: 0x309c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3190 as std::ffi::c_ushort,
            high: 0x3191 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3196 as std::ffi::c_ushort,
            high: 0x319f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3200 as std::ffi::c_ushort,
            high: 0x321e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x322a as std::ffi::c_ushort,
            high: 0x3243 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3250 as std::ffi::c_ushort,
            high: 0x3250 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3260 as std::ffi::c_ushort,
            high: 0x327d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x327f as std::ffi::c_ushort,
            high: 0x327f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x328a as std::ffi::c_ushort,
            high: 0x32b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x32c0 as std::ffi::c_ushort,
            high: 0x32fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3300 as std::ffi::c_ushort,
            high: 0x33ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4dc0 as std::ffi::c_ushort,
            high: 0x4dff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa490 as std::ffi::c_ushort,
            high: 0xa4c6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb29 as std::ffi::c_ushort,
            high: 0xfb29 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfdfc as std::ffi::c_ushort,
            high: 0xfdfd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe62 as std::ffi::c_ushort,
            high: 0xfe62 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe64 as std::ffi::c_ushort,
            high: 0xfe66 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe69 as std::ffi::c_ushort,
            high: 0xfe69 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff04 as std::ffi::c_ushort,
            high: 0xff04 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0b as std::ffi::c_ushort,
            high: 0xff0b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1c as std::ffi::c_ushort,
            high: 0xff1e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3e as std::ffi::c_ushort,
            high: 0xff3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff40 as std::ffi::c_ushort,
            high: 0xff40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5c as std::ffi::c_ushort,
            high: 0xff5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5e as std::ffi::c_ushort,
            high: 0xff5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe0 as std::ffi::c_ushort,
            high: 0xffe6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe8 as std::ffi::c_ushort,
            high: 0xffee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfffc as std::ffi::c_ushort,
            high: 0xfffd as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "853:26"]
static mut xmlSL: [xmlChLRange; 20] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10102 as std::ffi::c_uint,
            high: 0x10102 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10137 as std::ffi::c_uint,
            high: 0x1013f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d000 as std::ffi::c_uint,
            high: 0x1d0f5 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d100 as std::ffi::c_uint,
            high: 0x1d126 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d12a as std::ffi::c_uint,
            high: 0x1d164 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d16a as std::ffi::c_uint,
            high: 0x1d16c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d183 as std::ffi::c_uint,
            high: 0x1d184 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d18c as std::ffi::c_uint,
            high: 0x1d1a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d1ae as std::ffi::c_uint,
            high: 0x1d1dd as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d300 as std::ffi::c_uint,
            high: 0x1d356 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6c1 as std::ffi::c_uint,
            high: 0x1d6c1 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6db as std::ffi::c_uint,
            high: 0x1d6db as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6fb as std::ffi::c_uint,
            high: 0x1d6fb as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d715 as std::ffi::c_uint,
            high: 0x1d715 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d735 as std::ffi::c_uint,
            high: 0x1d735 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d74f as std::ffi::c_uint,
            high: 0x1d74f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d76f as std::ffi::c_uint,
            high: 0x1d76f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d789 as std::ffi::c_uint,
            high: 0x1d789 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7a9 as std::ffi::c_uint,
            high: 0x1d7a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7c3 as std::ffi::c_uint,
            high: 0x1d7c3 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "860:24"]
static mut xmlSG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 133 as std::ffi::c_int,
            nbLongRange: 20 as std::ffi::c_int,
            shortRange: xmlSS.as_ptr(),
            longRange: xmlSL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "862:26"]
static mut xmlScS: [xmlChSRange; 13] = [
    {
        let mut init = _xmlChSRange {
            low: 0x24 as std::ffi::c_ushort,
            high: 0x24 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa2 as std::ffi::c_ushort,
            high: 0xa5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9f2 as std::ffi::c_ushort,
            high: 0x9f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaf1 as std::ffi::c_ushort,
            high: 0xaf1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf9 as std::ffi::c_ushort,
            high: 0xbf9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe3f as std::ffi::c_ushort,
            high: 0xe3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x17db as std::ffi::c_ushort,
            high: 0x17db as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x20a0 as std::ffi::c_ushort,
            high: 0x20b1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfdfc as std::ffi::c_ushort,
            high: 0xfdfc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe69 as std::ffi::c_ushort,
            high: 0xfe69 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff04 as std::ffi::c_ushort,
            high: 0xff04 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe0 as std::ffi::c_ushort,
            high: 0xffe1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe5 as std::ffi::c_ushort,
            high: 0xffe6 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "866:24"]
static mut xmlScG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 13 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlScS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "868:26"]
static mut xmlSkS: [xmlChSRange; 22] = [
    {
        let mut init = _xmlChSRange {
            low: 0x5e as std::ffi::c_ushort,
            high: 0x5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60 as std::ffi::c_ushort,
            high: 0x60 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa8 as std::ffi::c_ushort,
            high: 0xa8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xaf as std::ffi::c_ushort,
            high: 0xaf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb4 as std::ffi::c_ushort,
            high: 0xb4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb8 as std::ffi::c_ushort,
            high: 0xb8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2c2 as std::ffi::c_ushort,
            high: 0x2c5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2d2 as std::ffi::c_ushort,
            high: 0x2df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e5 as std::ffi::c_ushort,
            high: 0x2ed as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ef as std::ffi::c_ushort,
            high: 0x2ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x374 as std::ffi::c_ushort,
            high: 0x375 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x384 as std::ffi::c_ushort,
            high: 0x385 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbd as std::ffi::c_ushort,
            high: 0x1fbd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fbf as std::ffi::c_ushort,
            high: 0x1fc1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fcd as std::ffi::c_ushort,
            high: 0x1fcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fdd as std::ffi::c_ushort,
            high: 0x1fdf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fed as std::ffi::c_ushort,
            high: 0x1fef as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1ffd as std::ffi::c_ushort,
            high: 0x1ffe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309b as std::ffi::c_ushort,
            high: 0x309c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff3e as std::ffi::c_ushort,
            high: 0xff3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff40 as std::ffi::c_ushort,
            high: 0xff40 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe3 as std::ffi::c_ushort,
            high: 0xffe3 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "874:24"]
static mut xmlSkG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 22 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlSkS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "876:26"]
static mut xmlSmS: [xmlChSRange; 48] = [
    {
        let mut init = _xmlChSRange {
            low: 0x2b as std::ffi::c_ushort,
            high: 0x2b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3c as std::ffi::c_ushort,
            high: 0x3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7c as std::ffi::c_ushort,
            high: 0x7c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x7e as std::ffi::c_ushort,
            high: 0x7e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac as std::ffi::c_ushort,
            high: 0xac as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb1 as std::ffi::c_ushort,
            high: 0xb1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xd7 as std::ffi::c_ushort,
            high: 0xd7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf7 as std::ffi::c_ushort,
            high: 0xf7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3f6 as std::ffi::c_ushort,
            high: 0x3f6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2044 as std::ffi::c_ushort,
            high: 0x2044 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2052 as std::ffi::c_ushort,
            high: 0x2052 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x207a as std::ffi::c_ushort,
            high: 0x207c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x208a as std::ffi::c_ushort,
            high: 0x208c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2140 as std::ffi::c_ushort,
            high: 0x2144 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x214b as std::ffi::c_ushort,
            high: 0x214b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2190 as std::ffi::c_ushort,
            high: 0x2194 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x219a as std::ffi::c_ushort,
            high: 0x219b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a0 as std::ffi::c_ushort,
            high: 0x21a0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a3 as std::ffi::c_ushort,
            high: 0x21a3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a6 as std::ffi::c_ushort,
            high: 0x21a6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21ae as std::ffi::c_ushort,
            high: 0x21ae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21ce as std::ffi::c_ushort,
            high: 0x21cf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d2 as std::ffi::c_ushort,
            high: 0x21d2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d4 as std::ffi::c_ushort,
            high: 0x21d4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21f4 as std::ffi::c_ushort,
            high: 0x22ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2308 as std::ffi::c_ushort,
            high: 0x230b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2320 as std::ffi::c_ushort,
            high: 0x2321 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x237c as std::ffi::c_ushort,
            high: 0x237c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x239b as std::ffi::c_ushort,
            high: 0x23b3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25b7 as std::ffi::c_ushort,
            high: 0x25b7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25c1 as std::ffi::c_ushort,
            high: 0x25c1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25f8 as std::ffi::c_ushort,
            high: 0x25ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x266f as std::ffi::c_ushort,
            high: 0x266f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27d0 as std::ffi::c_ushort,
            high: 0x27e5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27f0 as std::ffi::c_ushort,
            high: 0x27ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2900 as std::ffi::c_ushort,
            high: 0x2982 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2999 as std::ffi::c_ushort,
            high: 0x29d7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29dc as std::ffi::c_ushort,
            high: 0x29fb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x29fe as std::ffi::c_ushort,
            high: 0x2aff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb29 as std::ffi::c_ushort,
            high: 0xfb29 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe62 as std::ffi::c_ushort,
            high: 0xfe62 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfe64 as std::ffi::c_ushort,
            high: 0xfe66 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff0b as std::ffi::c_ushort,
            high: 0xff0b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff1c as std::ffi::c_ushort,
            high: 0xff1e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5c as std::ffi::c_ushort,
            high: 0xff5c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xff5e as std::ffi::c_ushort,
            high: 0xff5e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe2 as std::ffi::c_ushort,
            high: 0xffe2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe9 as std::ffi::c_ushort,
            high: 0xffec as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "889:26"]
static mut xmlSmL: [xmlChLRange; 10] = [
    {
        let mut init = _xmlChLRange {
            low: 0x1d6c1 as std::ffi::c_uint,
            high: 0x1d6c1 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6db as std::ffi::c_uint,
            high: 0x1d6db as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d6fb as std::ffi::c_uint,
            high: 0x1d6fb as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d715 as std::ffi::c_uint,
            high: 0x1d715 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d735 as std::ffi::c_uint,
            high: 0x1d735 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d74f as std::ffi::c_uint,
            high: 0x1d74f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d76f as std::ffi::c_uint,
            high: 0x1d76f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d789 as std::ffi::c_uint,
            high: 0x1d789 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7a9 as std::ffi::c_uint,
            high: 0x1d7a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d7c3 as std::ffi::c_uint,
            high: 0x1d7c3 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "893:24"]
static mut xmlSmG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 48 as std::ffi::c_int,
            nbLongRange: 10 as std::ffi::c_int,
            shortRange: xmlSmS.as_ptr(),
            longRange: xmlSmL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "895:26"]
static mut xmlSoS: [xmlChSRange; 103] = [
    {
        let mut init = _xmlChSRange {
            low: 0xa6 as std::ffi::c_ushort,
            high: 0xa7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa9 as std::ffi::c_ushort,
            high: 0xa9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xae as std::ffi::c_ushort,
            high: 0xae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb0 as std::ffi::c_ushort,
            high: 0xb0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb6 as std::ffi::c_ushort,
            high: 0xb6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x482 as std::ffi::c_ushort,
            high: 0x482 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x60e as std::ffi::c_ushort,
            high: 0x60f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e9 as std::ffi::c_ushort,
            high: 0x6e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6fd as std::ffi::c_ushort,
            high: 0x6fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9fa as std::ffi::c_ushort,
            high: 0x9fa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xb70 as std::ffi::c_ushort,
            high: 0xb70 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbf3 as std::ffi::c_ushort,
            high: 0xbf8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xbfa as std::ffi::c_ushort,
            high: 0xbfa as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf01 as std::ffi::c_ushort,
            high: 0xf03 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf13 as std::ffi::c_ushort,
            high: 0xf17 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf1a as std::ffi::c_ushort,
            high: 0xf1f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf34 as std::ffi::c_ushort,
            high: 0xf34 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf36 as std::ffi::c_ushort,
            high: 0xf36 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf38 as std::ffi::c_ushort,
            high: 0xf38 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfbe as std::ffi::c_ushort,
            high: 0xfc5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfc7 as std::ffi::c_ushort,
            high: 0xfcc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfcf as std::ffi::c_ushort,
            high: 0xfcf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1940 as std::ffi::c_ushort,
            high: 0x1940 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x19e0 as std::ffi::c_ushort,
            high: 0x19ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2100 as std::ffi::c_ushort,
            high: 0x2101 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2103 as std::ffi::c_ushort,
            high: 0x2106 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2108 as std::ffi::c_ushort,
            high: 0x2109 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2114 as std::ffi::c_ushort,
            high: 0x2114 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2116 as std::ffi::c_ushort,
            high: 0x2118 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x211e as std::ffi::c_ushort,
            high: 0x2123 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2125 as std::ffi::c_ushort,
            high: 0x2125 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2127 as std::ffi::c_ushort,
            high: 0x2127 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2129 as std::ffi::c_ushort,
            high: 0x2129 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212e as std::ffi::c_ushort,
            high: 0x212e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2132 as std::ffi::c_ushort,
            high: 0x2132 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x213a as std::ffi::c_ushort,
            high: 0x213b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x214a as std::ffi::c_ushort,
            high: 0x214a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2195 as std::ffi::c_ushort,
            high: 0x2199 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x219c as std::ffi::c_ushort,
            high: 0x219f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a1 as std::ffi::c_ushort,
            high: 0x21a2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a4 as std::ffi::c_ushort,
            high: 0x21a5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21a7 as std::ffi::c_ushort,
            high: 0x21ad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21af as std::ffi::c_ushort,
            high: 0x21cd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d0 as std::ffi::c_ushort,
            high: 0x21d1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d3 as std::ffi::c_ushort,
            high: 0x21d3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x21d5 as std::ffi::c_ushort,
            high: 0x21f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2300 as std::ffi::c_ushort,
            high: 0x2307 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x230c as std::ffi::c_ushort,
            high: 0x231f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2322 as std::ffi::c_ushort,
            high: 0x2328 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x232b as std::ffi::c_ushort,
            high: 0x237b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x237d as std::ffi::c_ushort,
            high: 0x239a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x23b7 as std::ffi::c_ushort,
            high: 0x23d0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2400 as std::ffi::c_ushort,
            high: 0x2426 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2440 as std::ffi::c_ushort,
            high: 0x244a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x249c as std::ffi::c_ushort,
            high: 0x24e9 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2500 as std::ffi::c_ushort,
            high: 0x25b6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25b8 as std::ffi::c_ushort,
            high: 0x25c0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x25c2 as std::ffi::c_ushort,
            high: 0x25f7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2600 as std::ffi::c_ushort,
            high: 0x2617 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2619 as std::ffi::c_ushort,
            high: 0x266e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2670 as std::ffi::c_ushort,
            high: 0x267d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2680 as std::ffi::c_ushort,
            high: 0x2691 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x26a0 as std::ffi::c_ushort,
            high: 0x26a1 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2701 as std::ffi::c_ushort,
            high: 0x2704 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2706 as std::ffi::c_ushort,
            high: 0x2709 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x270c as std::ffi::c_ushort,
            high: 0x2727 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2729 as std::ffi::c_ushort,
            high: 0x274b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x274d as std::ffi::c_ushort,
            high: 0x274d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x274f as std::ffi::c_ushort,
            high: 0x2752 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2756 as std::ffi::c_ushort,
            high: 0x2756 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2758 as std::ffi::c_ushort,
            high: 0x275e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2761 as std::ffi::c_ushort,
            high: 0x2767 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2794 as std::ffi::c_ushort,
            high: 0x2794 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2798 as std::ffi::c_ushort,
            high: 0x27af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x27b1 as std::ffi::c_ushort,
            high: 0x27be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2800 as std::ffi::c_ushort,
            high: 0x28ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2b00 as std::ffi::c_ushort,
            high: 0x2b0d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e80 as std::ffi::c_ushort,
            high: 0x2e99 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2e9b as std::ffi::c_ushort,
            high: 0x2ef3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2f00 as std::ffi::c_ushort,
            high: 0x2fd5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2ff0 as std::ffi::c_ushort,
            high: 0x2ffb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3004 as std::ffi::c_ushort,
            high: 0x3004 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3012 as std::ffi::c_ushort,
            high: 0x3013 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3020 as std::ffi::c_ushort,
            high: 0x3020 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3036 as std::ffi::c_ushort,
            high: 0x3037 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x303e as std::ffi::c_ushort,
            high: 0x303f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3190 as std::ffi::c_ushort,
            high: 0x3191 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3196 as std::ffi::c_ushort,
            high: 0x319f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3200 as std::ffi::c_ushort,
            high: 0x321e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x322a as std::ffi::c_ushort,
            high: 0x3243 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3250 as std::ffi::c_ushort,
            high: 0x3250 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3260 as std::ffi::c_ushort,
            high: 0x327d as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x327f as std::ffi::c_ushort,
            high: 0x327f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x328a as std::ffi::c_ushort,
            high: 0x32b0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x32c0 as std::ffi::c_ushort,
            high: 0x32fe as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3300 as std::ffi::c_ushort,
            high: 0x33ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4dc0 as std::ffi::c_ushort,
            high: 0x4dff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa490 as std::ffi::c_ushort,
            high: 0xa4c6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfdfd as std::ffi::c_ushort,
            high: 0xfdfd as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe4 as std::ffi::c_ushort,
            high: 0xffe4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffe8 as std::ffi::c_ushort,
            high: 0xffe8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xffed as std::ffi::c_ushort,
            high: 0xffee as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfffc as std::ffi::c_ushort,
            high: 0xfffd as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "922:26"]
static mut xmlSoL: [xmlChLRange; 10] = [
    {
        let mut init = _xmlChLRange {
            low: 0x10102 as std::ffi::c_uint,
            high: 0x10102 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x10137 as std::ffi::c_uint,
            high: 0x1013f as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d000 as std::ffi::c_uint,
            high: 0x1d0f5 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d100 as std::ffi::c_uint,
            high: 0x1d126 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d12a as std::ffi::c_uint,
            high: 0x1d164 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d16a as std::ffi::c_uint,
            high: 0x1d16c as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d183 as std::ffi::c_uint,
            high: 0x1d184 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d18c as std::ffi::c_uint,
            high: 0x1d1a9 as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d1ae as std::ffi::c_uint,
            high: 0x1d1dd as std::ffi::c_uint,
        };
        init
    },
    {
        let mut init = _xmlChLRange {
            low: 0x1d300 as std::ffi::c_uint,
            high: 0x1d356 as std::ffi::c_uint,
        };
        init
    },
];
#[c2rust::src_loc = "926:24"]
static mut xmlSoG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 103 as std::ffi::c_int,
            nbLongRange: 10 as std::ffi::c_int,
            shortRange: xmlSoS.as_ptr(),
            longRange: xmlSoL.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "928:26"]
static mut xmlZS: [xmlChSRange; 9] = [
    {
        let mut init = _xmlChSRange {
            low: 0x20 as std::ffi::c_ushort,
            high: 0x20 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa0 as std::ffi::c_ushort,
            high: 0xa0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1680 as std::ffi::c_ushort,
            high: 0x1680 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x180e as std::ffi::c_ushort,
            high: 0x180e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2000 as std::ffi::c_ushort,
            high: 0x200a as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2028 as std::ffi::c_ushort,
            high: 0x2029 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x202f as std::ffi::c_ushort,
            high: 0x202f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x205f as std::ffi::c_ushort,
            high: 0x205f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3000 as std::ffi::c_ushort,
            high: 0x3000 as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "931:24"]
static mut xmlZG: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 9 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlZS.as_ptr(),
            longRange: NULL as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "933:28"]
static mut xmlUnicodeBlockTbl: xmlUnicodeNameTable = unsafe {
    {
        let mut init = xmlUnicodeNameTable {
            table: xmlUnicodeBlocks.as_ptr(),
            numentries: 128 as std::ffi::c_int,
        };
        init
    }
};
#[c2rust::src_loc = "934:28"]
static mut xmlUnicodeCatTbl: xmlUnicodeNameTable = unsafe {
    {
        let mut init = xmlUnicodeNameTable {
            table: xmlUnicodeCats.as_ptr() as *mut _,
            numentries: 36 as std::ffi::c_int,
        };
        init
    }
};
#[c2rust::src_loc = "945:1"]
unsafe extern "C" fn xmlUnicodeLookup(
    mut tptr: *mut xmlUnicodeNameTable,
    mut tname: *const std::ffi::c_char,
) -> Option<xmlIntFunc> {
    let mut low: std::ffi::c_int = 0;
    let mut high: std::ffi::c_int = 0;
    let mut mid: std::ffi::c_int = 0;
    let mut cmp: std::ffi::c_int = 0;
    let mut sptr: *const xmlUnicodeRange = 0 as *const xmlUnicodeRange;
    if tptr.is_null() || tname.is_null() {
        return None;
    }
    low = 0 as std::ffi::c_int;
    high = (*tptr).numentries - 1 as std::ffi::c_int;
    sptr = (*tptr).table;
    while low <= high {
        mid = (low + high) / 2 as std::ffi::c_int;
        cmp = strcmp(tname, (*sptr.offset(mid as isize)).rangename);
        if cmp == 0 as std::ffi::c_int {
            return (*sptr.offset(mid as isize)).func;
        }
        if cmp < 0 as std::ffi::c_int {
            high = mid - 1 as std::ffi::c_int;
        } else {
            low = mid + 1 as std::ffi::c_int;
        }
    }
    return None;
}
#[no_mangle]
#[c2rust::src_loc = "975:1"]
pub unsafe extern "C" fn xmlUCSIsAegeanNumbers(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10100 as std::ffi::c_int && code <= 0x1013f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "988:1"]
pub unsafe extern "C" fn xmlUCSIsAlphabeticPresentationForms(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xfb00 as std::ffi::c_int && code <= 0xfb4f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1001:1"]
pub unsafe extern "C" fn xmlUCSIsArabic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x600 as std::ffi::c_int && code <= 0x6ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1014:1"]
pub unsafe extern "C" fn xmlUCSIsArabicPresentationFormsA(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xfb50 as std::ffi::c_int && code <= 0xfdff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1027:1"]
pub unsafe extern "C" fn xmlUCSIsArabicPresentationFormsB(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xfe70 as std::ffi::c_int && code <= 0xfeff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1040:1"]
pub unsafe extern "C" fn xmlUCSIsArmenian(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x530 as std::ffi::c_int && code <= 0x58f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1053:1"]
pub unsafe extern "C" fn xmlUCSIsArrows(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2190 as std::ffi::c_int && code <= 0x21ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1066:1"]
pub unsafe extern "C" fn xmlUCSIsBasicLatin(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0 as std::ffi::c_int && code <= 0x7f as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1079:1"]
pub unsafe extern "C" fn xmlUCSIsBengali(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x980 as std::ffi::c_int && code <= 0x9ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1092:1"]
pub unsafe extern "C" fn xmlUCSIsBlockElements(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2580 as std::ffi::c_int && code <= 0x259f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1105:1"]
pub unsafe extern "C" fn xmlUCSIsBopomofo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x3100 as std::ffi::c_int && code <= 0x312f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1118:1"]
pub unsafe extern "C" fn xmlUCSIsBopomofoExtended(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x31a0 as std::ffi::c_int && code <= 0x31bf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1131:1"]
pub unsafe extern "C" fn xmlUCSIsBoxDrawing(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2500 as std::ffi::c_int && code <= 0x257f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1144:1"]
pub unsafe extern "C" fn xmlUCSIsBraillePatterns(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2800 as std::ffi::c_int && code <= 0x28ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1157:1"]
pub unsafe extern "C" fn xmlUCSIsBuhid(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1740 as std::ffi::c_int && code <= 0x175f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1170:1"]
pub unsafe extern "C" fn xmlUCSIsByzantineMusicalSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x1d000 as std::ffi::c_int && code <= 0x1d0ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1183:1"]
pub unsafe extern "C" fn xmlUCSIsCJKCompatibility(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x3300 as std::ffi::c_int && code <= 0x33ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1196:1"]
pub unsafe extern "C" fn xmlUCSIsCJKCompatibilityForms(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xfe30 as std::ffi::c_int && code <= 0xfe4f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1209:1"]
pub unsafe extern "C" fn xmlUCSIsCJKCompatibilityIdeographs(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xf900 as std::ffi::c_int && code <= 0xfaff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1222:1"]
pub unsafe extern "C" fn xmlUCSIsCJKCompatibilityIdeographsSupplement(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2f800 as std::ffi::c_int && code <= 0x2fa1f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1235:1"]
pub unsafe extern "C" fn xmlUCSIsCJKRadicalsSupplement(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2e80 as std::ffi::c_int && code <= 0x2eff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1248:1"]
pub unsafe extern "C" fn xmlUCSIsCJKSymbolsandPunctuation(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x3000 as std::ffi::c_int && code <= 0x303f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1261:1"]
pub unsafe extern "C" fn xmlUCSIsCJKUnifiedIdeographs(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x4e00 as std::ffi::c_int && code <= 0x9fff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1274:1"]
pub unsafe extern "C" fn xmlUCSIsCJKUnifiedIdeographsExtensionA(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x3400 as std::ffi::c_int && code <= 0x4dbf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1287:1"]
pub unsafe extern "C" fn xmlUCSIsCJKUnifiedIdeographsExtensionB(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x20000 as std::ffi::c_int && code <= 0x2a6df as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1300:1"]
pub unsafe extern "C" fn xmlUCSIsCherokee(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x13a0 as std::ffi::c_int && code <= 0x13ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1313:1"]
pub unsafe extern "C" fn xmlUCSIsCombiningDiacriticalMarks(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x300 as std::ffi::c_int && code <= 0x36f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1326:1"]
pub unsafe extern "C" fn xmlUCSIsCombiningDiacriticalMarksforSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x20d0 as std::ffi::c_int && code <= 0x20ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1339:1"]
pub unsafe extern "C" fn xmlUCSIsCombiningHalfMarks(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xfe20 as std::ffi::c_int && code <= 0xfe2f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1352:1"]
pub unsafe extern "C" fn xmlUCSIsCombiningMarksforSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x20d0 as std::ffi::c_int && code <= 0x20ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1365:1"]
pub unsafe extern "C" fn xmlUCSIsControlPictures(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2400 as std::ffi::c_int && code <= 0x243f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1378:1"]
pub unsafe extern "C" fn xmlUCSIsCurrencySymbols(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x20a0 as std::ffi::c_int && code <= 0x20cf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1391:1"]
pub unsafe extern "C" fn xmlUCSIsCypriotSyllabary(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10800 as std::ffi::c_int && code <= 0x1083f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1404:1"]
pub unsafe extern "C" fn xmlUCSIsCyrillic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x400 as std::ffi::c_int && code <= 0x4ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1417:1"]
pub unsafe extern "C" fn xmlUCSIsCyrillicSupplement(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x500 as std::ffi::c_int && code <= 0x52f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1430:1"]
pub unsafe extern "C" fn xmlUCSIsDeseret(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10400 as std::ffi::c_int && code <= 0x1044f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1443:1"]
pub unsafe extern "C" fn xmlUCSIsDevanagari(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x900 as std::ffi::c_int && code <= 0x97f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1456:1"]
pub unsafe extern "C" fn xmlUCSIsDingbats(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2700 as std::ffi::c_int && code <= 0x27bf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1469:1"]
pub unsafe extern "C" fn xmlUCSIsEnclosedAlphanumerics(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2460 as std::ffi::c_int && code <= 0x24ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1482:1"]
pub unsafe extern "C" fn xmlUCSIsEnclosedCJKLettersandMonths(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x3200 as std::ffi::c_int && code <= 0x32ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1495:1"]
pub unsafe extern "C" fn xmlUCSIsEthiopic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1200 as std::ffi::c_int && code <= 0x137f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1508:1"]
pub unsafe extern "C" fn xmlUCSIsGeneralPunctuation(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2000 as std::ffi::c_int && code <= 0x206f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1521:1"]
pub unsafe extern "C" fn xmlUCSIsGeometricShapes(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x25a0 as std::ffi::c_int && code <= 0x25ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1534:1"]
pub unsafe extern "C" fn xmlUCSIsGeorgian(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10a0 as std::ffi::c_int && code <= 0x10ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1547:1"]
pub unsafe extern "C" fn xmlUCSIsGothic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10330 as std::ffi::c_int && code <= 0x1034f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1560:1"]
pub unsafe extern "C" fn xmlUCSIsGreek(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x370 as std::ffi::c_int && code <= 0x3ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1573:1"]
pub unsafe extern "C" fn xmlUCSIsGreekExtended(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1f00 as std::ffi::c_int && code <= 0x1fff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1586:1"]
pub unsafe extern "C" fn xmlUCSIsGreekandCoptic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x370 as std::ffi::c_int && code <= 0x3ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1599:1"]
pub unsafe extern "C" fn xmlUCSIsGujarati(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xa80 as std::ffi::c_int && code <= 0xaff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1612:1"]
pub unsafe extern "C" fn xmlUCSIsGurmukhi(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xa00 as std::ffi::c_int && code <= 0xa7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1625:1"]
pub unsafe extern "C" fn xmlUCSIsHalfwidthandFullwidthForms(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xff00 as std::ffi::c_int && code <= 0xffef as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1638:1"]
pub unsafe extern "C" fn xmlUCSIsHangulCompatibilityJamo(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x3130 as std::ffi::c_int && code <= 0x318f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1651:1"]
pub unsafe extern "C" fn xmlUCSIsHangulJamo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1100 as std::ffi::c_int && code <= 0x11ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1664:1"]
pub unsafe extern "C" fn xmlUCSIsHangulSyllables(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xac00 as std::ffi::c_int && code <= 0xd7af as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1677:1"]
pub unsafe extern "C" fn xmlUCSIsHanunoo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1720 as std::ffi::c_int && code <= 0x173f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1690:1"]
pub unsafe extern "C" fn xmlUCSIsHebrew(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x590 as std::ffi::c_int && code <= 0x5ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1703:1"]
pub unsafe extern "C" fn xmlUCSIsHighPrivateUseSurrogates(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xdb80 as std::ffi::c_int && code <= 0xdbff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1716:1"]
pub unsafe extern "C" fn xmlUCSIsHighSurrogates(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xd800 as std::ffi::c_int && code <= 0xdb7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1729:1"]
pub unsafe extern "C" fn xmlUCSIsHiragana(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x3040 as std::ffi::c_int && code <= 0x309f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1742:1"]
pub unsafe extern "C" fn xmlUCSIsIPAExtensions(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x250 as std::ffi::c_int && code <= 0x2af as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1755:1"]
pub unsafe extern "C" fn xmlUCSIsIdeographicDescriptionCharacters(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2ff0 as std::ffi::c_int && code <= 0x2fff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1768:1"]
pub unsafe extern "C" fn xmlUCSIsKanbun(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x3190 as std::ffi::c_int && code <= 0x319f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1781:1"]
pub unsafe extern "C" fn xmlUCSIsKangxiRadicals(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2f00 as std::ffi::c_int && code <= 0x2fdf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1794:1"]
pub unsafe extern "C" fn xmlUCSIsKannada(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xc80 as std::ffi::c_int && code <= 0xcff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1807:1"]
pub unsafe extern "C" fn xmlUCSIsKatakana(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x30a0 as std::ffi::c_int && code <= 0x30ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1820:1"]
pub unsafe extern "C" fn xmlUCSIsKatakanaPhoneticExtensions(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x31f0 as std::ffi::c_int && code <= 0x31ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1833:1"]
pub unsafe extern "C" fn xmlUCSIsKhmer(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1780 as std::ffi::c_int && code <= 0x17ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1846:1"]
pub unsafe extern "C" fn xmlUCSIsKhmerSymbols(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x19e0 as std::ffi::c_int && code <= 0x19ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1859:1"]
pub unsafe extern "C" fn xmlUCSIsLao(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xe80 as std::ffi::c_int && code <= 0xeff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1872:1"]
pub unsafe extern "C" fn xmlUCSIsLatin1Supplement(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x80 as std::ffi::c_int && code <= 0xff as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1885:1"]
pub unsafe extern "C" fn xmlUCSIsLatinExtendedA(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x100 as std::ffi::c_int && code <= 0x17f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1898:1"]
pub unsafe extern "C" fn xmlUCSIsLatinExtendedB(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x180 as std::ffi::c_int && code <= 0x24f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1911:1"]
pub unsafe extern "C" fn xmlUCSIsLatinExtendedAdditional(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x1e00 as std::ffi::c_int && code <= 0x1eff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1924:1"]
pub unsafe extern "C" fn xmlUCSIsLetterlikeSymbols(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2100 as std::ffi::c_int && code <= 0x214f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1937:1"]
pub unsafe extern "C" fn xmlUCSIsLimbu(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1900 as std::ffi::c_int && code <= 0x194f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1950:1"]
pub unsafe extern "C" fn xmlUCSIsLinearBIdeograms(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10080 as std::ffi::c_int && code <= 0x100ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1963:1"]
pub unsafe extern "C" fn xmlUCSIsLinearBSyllabary(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10000 as std::ffi::c_int && code <= 0x1007f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1976:1"]
pub unsafe extern "C" fn xmlUCSIsLowSurrogates(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xdc00 as std::ffi::c_int && code <= 0xdfff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1989:1"]
pub unsafe extern "C" fn xmlUCSIsMalayalam(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xd00 as std::ffi::c_int && code <= 0xd7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2002:1"]
pub unsafe extern "C" fn xmlUCSIsMathematicalAlphanumericSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x1d400 as std::ffi::c_int && code <= 0x1d7ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2015:1"]
pub unsafe extern "C" fn xmlUCSIsMathematicalOperators(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2200 as std::ffi::c_int && code <= 0x22ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2028:1"]
pub unsafe extern "C" fn xmlUCSIsMiscellaneousMathematicalSymbolsA(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x27c0 as std::ffi::c_int && code <= 0x27ef as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2041:1"]
pub unsafe extern "C" fn xmlUCSIsMiscellaneousMathematicalSymbolsB(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2980 as std::ffi::c_int && code <= 0x29ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2054:1"]
pub unsafe extern "C" fn xmlUCSIsMiscellaneousSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2600 as std::ffi::c_int && code <= 0x26ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2067:1"]
pub unsafe extern "C" fn xmlUCSIsMiscellaneousSymbolsandArrows(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2b00 as std::ffi::c_int && code <= 0x2bff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2080:1"]
pub unsafe extern "C" fn xmlUCSIsMiscellaneousTechnical(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2300 as std::ffi::c_int && code <= 0x23ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2093:1"]
pub unsafe extern "C" fn xmlUCSIsMongolian(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1800 as std::ffi::c_int && code <= 0x18af as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2106:1"]
pub unsafe extern "C" fn xmlUCSIsMusicalSymbols(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1d100 as std::ffi::c_int && code <= 0x1d1ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2119:1"]
pub unsafe extern "C" fn xmlUCSIsMyanmar(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1000 as std::ffi::c_int && code <= 0x109f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2132:1"]
pub unsafe extern "C" fn xmlUCSIsNumberForms(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2150 as std::ffi::c_int && code <= 0x218f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2145:1"]
pub unsafe extern "C" fn xmlUCSIsOgham(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1680 as std::ffi::c_int && code <= 0x169f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2158:1"]
pub unsafe extern "C" fn xmlUCSIsOldItalic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10300 as std::ffi::c_int && code <= 0x1032f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2171:1"]
pub unsafe extern "C" fn xmlUCSIsOpticalCharacterRecognition(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2440 as std::ffi::c_int && code <= 0x245f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2184:1"]
pub unsafe extern "C" fn xmlUCSIsOriya(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xb00 as std::ffi::c_int && code <= 0xb7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2197:1"]
pub unsafe extern "C" fn xmlUCSIsOsmanya(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10480 as std::ffi::c_int && code <= 0x104af as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2210:1"]
pub unsafe extern "C" fn xmlUCSIsPhoneticExtensions(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1d00 as std::ffi::c_int && code <= 0x1d7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2223:1"]
pub unsafe extern "C" fn xmlUCSIsPrivateUse(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xe000 as std::ffi::c_int && code <= 0xf8ff as std::ffi::c_int
        || code >= 0xf0000 as std::ffi::c_int && code <= 0xfffff as std::ffi::c_int
        || code >= 0x100000 as std::ffi::c_int && code <= 0x10ffff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2238:1"]
pub unsafe extern "C" fn xmlUCSIsPrivateUseArea(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xe000 as std::ffi::c_int && code <= 0xf8ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2251:1"]
pub unsafe extern "C" fn xmlUCSIsRunic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x16a0 as std::ffi::c_int && code <= 0x16ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2264:1"]
pub unsafe extern "C" fn xmlUCSIsShavian(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10450 as std::ffi::c_int && code <= 0x1047f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2277:1"]
pub unsafe extern "C" fn xmlUCSIsSinhala(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xd80 as std::ffi::c_int && code <= 0xdff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2290:1"]
pub unsafe extern "C" fn xmlUCSIsSmallFormVariants(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xfe50 as std::ffi::c_int && code <= 0xfe6f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2303:1"]
pub unsafe extern "C" fn xmlUCSIsSpacingModifierLetters(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2b0 as std::ffi::c_int && code <= 0x2ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2316:1"]
pub unsafe extern "C" fn xmlUCSIsSpecials(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xfff0 as std::ffi::c_int && code <= 0xffff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2329:1"]
pub unsafe extern "C" fn xmlUCSIsSuperscriptsandSubscripts(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2070 as std::ffi::c_int && code <= 0x209f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2342:1"]
pub unsafe extern "C" fn xmlUCSIsSupplementalArrowsA(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x27f0 as std::ffi::c_int && code <= 0x27ff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2355:1"]
pub unsafe extern "C" fn xmlUCSIsSupplementalArrowsB(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x2900 as std::ffi::c_int && code <= 0x297f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2368:1"]
pub unsafe extern "C" fn xmlUCSIsSupplementalMathematicalOperators(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x2a00 as std::ffi::c_int && code <= 0x2aff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2381:1"]
pub unsafe extern "C" fn xmlUCSIsSupplementaryPrivateUseAreaA(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xf0000 as std::ffi::c_int && code <= 0xfffff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2394:1"]
pub unsafe extern "C" fn xmlUCSIsSupplementaryPrivateUseAreaB(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x100000 as std::ffi::c_int && code <= 0x10ffff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2407:1"]
pub unsafe extern "C" fn xmlUCSIsSyriac(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x700 as std::ffi::c_int && code <= 0x74f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2420:1"]
pub unsafe extern "C" fn xmlUCSIsTagalog(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1700 as std::ffi::c_int && code <= 0x171f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2433:1"]
pub unsafe extern "C" fn xmlUCSIsTagbanwa(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1760 as std::ffi::c_int && code <= 0x177f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2446:1"]
pub unsafe extern "C" fn xmlUCSIsTags(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xe0000 as std::ffi::c_int && code <= 0xe007f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2459:1"]
pub unsafe extern "C" fn xmlUCSIsTaiLe(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1950 as std::ffi::c_int && code <= 0x197f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2472:1"]
pub unsafe extern "C" fn xmlUCSIsTaiXuanJingSymbols(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x1d300 as std::ffi::c_int && code <= 0x1d35f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2485:1"]
pub unsafe extern "C" fn xmlUCSIsTamil(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xb80 as std::ffi::c_int && code <= 0xbff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2498:1"]
pub unsafe extern "C" fn xmlUCSIsTelugu(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xc00 as std::ffi::c_int && code <= 0xc7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2511:1"]
pub unsafe extern "C" fn xmlUCSIsThaana(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x780 as std::ffi::c_int && code <= 0x7bf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2524:1"]
pub unsafe extern "C" fn xmlUCSIsThai(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xe00 as std::ffi::c_int && code <= 0xe7f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2537:1"]
pub unsafe extern "C" fn xmlUCSIsTibetan(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xf00 as std::ffi::c_int && code <= 0xfff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2550:1"]
pub unsafe extern "C" fn xmlUCSIsUgaritic(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x10380 as std::ffi::c_int && code <= 0x1039f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2563:1"]
pub unsafe extern "C" fn xmlUCSIsUnifiedCanadianAboriginalSyllabics(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x1400 as std::ffi::c_int && code <= 0x167f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2576:1"]
pub unsafe extern "C" fn xmlUCSIsVariationSelectors(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xfe00 as std::ffi::c_int && code <= 0xfe0f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2589:1"]
pub unsafe extern "C" fn xmlUCSIsVariationSelectorsSupplement(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0xe0100 as std::ffi::c_int && code <= 0xe01ef as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2602:1"]
pub unsafe extern "C" fn xmlUCSIsYiRadicals(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xa490 as std::ffi::c_int && code <= 0xa4cf as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2615:1"]
pub unsafe extern "C" fn xmlUCSIsYiSyllables(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0xa000 as std::ffi::c_int && code <= 0xa48f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2628:1"]
pub unsafe extern "C" fn xmlUCSIsYijingHexagramSymbols(
    mut code: std::ffi::c_int,
) -> std::ffi::c_int {
    return (code >= 0x4dc0 as std::ffi::c_int && code <= 0x4dff as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2642:1"]
pub unsafe extern "C" fn xmlUCSIsBlock(
    mut code: std::ffi::c_int,
    mut block: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut func: Option<xmlIntFunc> = None;
    func = xmlUnicodeLookup(&mut xmlUnicodeBlockTbl, block);
    if func.is_none() {
        return -(1 as std::ffi::c_int);
    }
    return func.expect("non-null function pointer")(code);
}
#[no_mangle]
#[c2rust::src_loc = "2660:1"]
pub unsafe extern "C" fn xmlUCSIsCatC(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlCG);
}
#[no_mangle]
#[c2rust::src_loc = "2673:1"]
pub unsafe extern "C" fn xmlUCSIsCatCc(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0 as std::ffi::c_int && code <= 0x1f as std::ffi::c_int
        || code >= 0x7f as std::ffi::c_int && code <= 0x9f as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2687:1"]
pub unsafe extern "C" fn xmlUCSIsCatCf(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlCfG);
}
#[no_mangle]
#[c2rust::src_loc = "2700:1"]
pub unsafe extern "C" fn xmlUCSIsCatCo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0xe000 as std::ffi::c_int
        || code == 0xf8ff as std::ffi::c_int
        || code == 0xf0000 as std::ffi::c_int
        || code == 0xffffd as std::ffi::c_int
        || code == 0x100000 as std::ffi::c_int
        || code == 0x10fffd as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2718:1"]
pub unsafe extern "C" fn xmlUCSIsCatCs(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0xd800 as std::ffi::c_int
        || code >= 0xdb7f as std::ffi::c_int && code <= 0xdb80 as std::ffi::c_int
        || code >= 0xdbff as std::ffi::c_int && code <= 0xdc00 as std::ffi::c_int
        || code == 0xdfff as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2734:1"]
pub unsafe extern "C" fn xmlUCSIsCatL(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLG);
}
#[no_mangle]
#[c2rust::src_loc = "2747:1"]
pub unsafe extern "C" fn xmlUCSIsCatLl(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLlG);
}
#[no_mangle]
#[c2rust::src_loc = "2760:1"]
pub unsafe extern "C" fn xmlUCSIsCatLm(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLmG);
}
#[no_mangle]
#[c2rust::src_loc = "2773:1"]
pub unsafe extern "C" fn xmlUCSIsCatLo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLoG);
}
#[no_mangle]
#[c2rust::src_loc = "2786:1"]
pub unsafe extern "C" fn xmlUCSIsCatLt(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLtG);
}
#[no_mangle]
#[c2rust::src_loc = "2799:1"]
pub unsafe extern "C" fn xmlUCSIsCatLu(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlLuG);
}
#[no_mangle]
#[c2rust::src_loc = "2812:1"]
pub unsafe extern "C" fn xmlUCSIsCatM(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlMG);
}
#[no_mangle]
#[c2rust::src_loc = "2825:1"]
pub unsafe extern "C" fn xmlUCSIsCatMc(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlMcG);
}
#[no_mangle]
#[c2rust::src_loc = "2838:1"]
pub unsafe extern "C" fn xmlUCSIsCatMe(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x488 as std::ffi::c_int && code <= 0x489 as std::ffi::c_int
        || code == 0x6de as std::ffi::c_int
        || code >= 0x20dd as std::ffi::c_int && code <= 0x20e0 as std::ffi::c_int
        || code >= 0x20e2 as std::ffi::c_int && code <= 0x20e4 as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2854:1"]
pub unsafe extern "C" fn xmlUCSIsCatMn(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlMnG);
}
#[no_mangle]
#[c2rust::src_loc = "2867:1"]
pub unsafe extern "C" fn xmlUCSIsCatN(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlNG);
}
#[no_mangle]
#[c2rust::src_loc = "2880:1"]
pub unsafe extern "C" fn xmlUCSIsCatNd(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlNdG);
}
#[no_mangle]
#[c2rust::src_loc = "2893:1"]
pub unsafe extern "C" fn xmlUCSIsCatNl(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code >= 0x16ee as std::ffi::c_int && code <= 0x16f0 as std::ffi::c_int
        || code >= 0x2160 as std::ffi::c_int && code <= 0x2183 as std::ffi::c_int
        || code == 0x3007 as std::ffi::c_int
        || code >= 0x3021 as std::ffi::c_int && code <= 0x3029 as std::ffi::c_int
        || code >= 0x3038 as std::ffi::c_int && code <= 0x303a as std::ffi::c_int
        || code == 0x1034a as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2911:1"]
pub unsafe extern "C" fn xmlUCSIsCatNo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlNoG);
}
#[no_mangle]
#[c2rust::src_loc = "2924:1"]
pub unsafe extern "C" fn xmlUCSIsCatP(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlPG);
}
#[no_mangle]
#[c2rust::src_loc = "2937:1"]
pub unsafe extern "C" fn xmlUCSIsCatPc(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0x5f as std::ffi::c_int
        || code >= 0x203f as std::ffi::c_int && code <= 0x2040 as std::ffi::c_int
        || code == 0x2054 as std::ffi::c_int
        || code == 0x30fb as std::ffi::c_int
        || code >= 0xfe33 as std::ffi::c_int && code <= 0xfe34 as std::ffi::c_int
        || code >= 0xfe4d as std::ffi::c_int && code <= 0xfe4f as std::ffi::c_int
        || code == 0xff3f as std::ffi::c_int
        || code == 0xff65 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2957:1"]
pub unsafe extern "C" fn xmlUCSIsCatPd(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlPdG);
}
#[no_mangle]
#[c2rust::src_loc = "2970:1"]
pub unsafe extern "C" fn xmlUCSIsCatPe(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlPeG);
}
#[no_mangle]
#[c2rust::src_loc = "2983:1"]
pub unsafe extern "C" fn xmlUCSIsCatPf(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0xbb as std::ffi::c_int
        || code == 0x2019 as std::ffi::c_int
        || code == 0x201d as std::ffi::c_int
        || code == 0x203a as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2999:1"]
pub unsafe extern "C" fn xmlUCSIsCatPi(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0xab as std::ffi::c_int
        || code == 0x2018 as std::ffi::c_int
        || code >= 0x201b as std::ffi::c_int && code <= 0x201c as std::ffi::c_int
        || code == 0x201f as std::ffi::c_int
        || code == 0x2039 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3016:1"]
pub unsafe extern "C" fn xmlUCSIsCatPo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlPoG);
}
#[no_mangle]
#[c2rust::src_loc = "3029:1"]
pub unsafe extern "C" fn xmlUCSIsCatPs(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlPsG);
}
#[no_mangle]
#[c2rust::src_loc = "3042:1"]
pub unsafe extern "C" fn xmlUCSIsCatS(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlSG);
}
#[no_mangle]
#[c2rust::src_loc = "3055:1"]
pub unsafe extern "C" fn xmlUCSIsCatSc(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlScG);
}
#[no_mangle]
#[c2rust::src_loc = "3068:1"]
pub unsafe extern "C" fn xmlUCSIsCatSk(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlSkG);
}
#[no_mangle]
#[c2rust::src_loc = "3081:1"]
pub unsafe extern "C" fn xmlUCSIsCatSm(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlSmG);
}
#[no_mangle]
#[c2rust::src_loc = "3094:1"]
pub unsafe extern "C" fn xmlUCSIsCatSo(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlSoG);
}
#[no_mangle]
#[c2rust::src_loc = "3107:1"]
pub unsafe extern "C" fn xmlUCSIsCatZ(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return xmlCharInRange(code as std::ffi::c_uint, &mut xmlZG);
}
#[no_mangle]
#[c2rust::src_loc = "3120:1"]
pub unsafe extern "C" fn xmlUCSIsCatZl(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0x2028 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3133:1"]
pub unsafe extern "C" fn xmlUCSIsCatZp(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0x2029 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3146:1"]
pub unsafe extern "C" fn xmlUCSIsCatZs(mut code: std::ffi::c_int) -> std::ffi::c_int {
    return (code == 0x20 as std::ffi::c_int
        || code == 0xa0 as std::ffi::c_int
        || code == 0x1680 as std::ffi::c_int
        || code == 0x180e as std::ffi::c_int
        || code >= 0x2000 as std::ffi::c_int && code <= 0x200a as std::ffi::c_int
        || code == 0x202f as std::ffi::c_int
        || code == 0x205f as std::ffi::c_int
        || code == 0x3000 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3167:1"]
pub unsafe extern "C" fn xmlUCSIsCat(
    mut code: std::ffi::c_int,
    mut cat: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut func: Option<xmlIntFunc> = None;
    func = xmlUnicodeLookup(&mut xmlUnicodeCatTbl, cat);
    if func.is_none() {
        return -(1 as std::ffi::c_int);
    }
    return func.expect("non-null function pointer")(code);
}
