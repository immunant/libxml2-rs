use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:12"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlStrstr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "63:11"]
        pub fn xmlStrcmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:12"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:12"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:12"]
pub mod struct_FILE_h {
    #[derive(Copy, Clone, BitfieldStruct)]
    #[repr(C)]
    #[c2rust::src_loc = "50:8"]
    pub struct _IO_FILE {
        pub _flags: std::ffi::c_int,
        pub _IO_read_ptr: *mut std::ffi::c_char,
        pub _IO_read_end: *mut std::ffi::c_char,
        pub _IO_read_base: *mut std::ffi::c_char,
        pub _IO_write_base: *mut std::ffi::c_char,
        pub _IO_write_ptr: *mut std::ffi::c_char,
        pub _IO_write_end: *mut std::ffi::c_char,
        pub _IO_buf_base: *mut std::ffi::c_char,
        pub _IO_buf_end: *mut std::ffi::c_char,
        pub _IO_save_base: *mut std::ffi::c_char,
        pub _IO_backup_base: *mut std::ffi::c_char,
        pub _IO_save_end: *mut std::ffi::c_char,
        pub _markers: *mut _IO_marker,
        pub _chain: *mut _IO_FILE,
        pub _fileno: std::ffi::c_int,
        #[bitfield(name = "_flags2", ty = "std::ffi::c_int", bits = "0..=23")]
        pub _flags2: [u8; 3],
        pub _short_backupbuf: [std::ffi::c_char; 1],
        pub _old_offset: __off_t,
        pub _cur_column: std::ffi::c_ushort,
        pub _vtable_offset: std::ffi::c_schar,
        pub _shortbuf: [std::ffi::c_char; 1],
        pub _lock: *mut std::ffi::c_void,
        pub _offset: __off64_t,
        pub _codecvt: *mut _IO_codecvt,
        pub _wide_data: *mut _IO_wide_data,
        pub _freeres_list: *mut _IO_FILE,
        pub _freeres_buf: *mut std::ffi::c_void,
        pub _prevchain: *mut *mut _IO_FILE,
        pub _mode: std::ffi::c_int,
        pub _unused2: [std::ffi::c_char; 20],
    }
    #[c2rust::src_loc = "44:1"]
    pub type _IO_lock_t = ();
    use super::types_h::{__off64_t, __off_t};
    extern "C" {
        #[c2rust::src_loc = "39:8"]
        pub type _IO_wide_data;
        #[c2rust::src_loc = "38:8"]
        pub type _IO_codecvt;
        #[c2rust::src_loc = "37:8"]
        pub type _IO_marker;
    }
}
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:12"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:16"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "87:1"]
    pub type xmlStrdupFunc =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:16"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "76:1"]
    pub type xmlError = _xmlError;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "78:8"]
    pub struct _xmlError {
        pub domain: std::ffi::c_int,
        pub code: std::ffi::c_int,
        pub message: *mut std::ffi::c_char,
        pub level: xmlErrorLevel,
        pub file: *mut std::ffi::c_char,
        pub line: std::ffi::c_int,
        pub str1: *mut std::ffi::c_char,
        pub str2: *mut std::ffi::c_char,
        pub str3: *mut std::ffi::c_char,
        pub int1: std::ffi::c_int,
        pub int2: std::ffi::c_int,
        pub ctxt: *mut std::ffi::c_void,
        pub node: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "24:9"]
    pub type xmlErrorLevel = std::ffi::c_uint;
    #[c2rust::src_loc = "28:5"]
    pub const XML_ERR_FATAL: xmlErrorLevel = 3;
    #[c2rust::src_loc = "27:5"]
    pub const XML_ERR_ERROR: xmlErrorLevel = 2;
    #[c2rust::src_loc = "26:5"]
    pub const XML_ERR_WARNING: xmlErrorLevel = 1;
    #[c2rust::src_loc = "25:5"]
    pub const XML_ERR_NONE: xmlErrorLevel = 0;
    #[c2rust::src_loc = "856:1"]
    pub type xmlStructuredErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> ()>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlErrorPtr = *mut xmlError;
    #[c2rust::src_loc = "36:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed = 9;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed = 8;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed = 6;
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed = 5;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed = 0;
    #[c2rust::src_loc = "99:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: C2RustUnnamed_0 = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: C2RustUnnamed_0 = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: C2RustUnnamed_0 = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: C2RustUnnamed_0 = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: C2RustUnnamed_0 = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: C2RustUnnamed_0 = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: C2RustUnnamed_0 = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: C2RustUnnamed_0 = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: C2RustUnnamed_0 = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: C2RustUnnamed_0 = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: C2RustUnnamed_0 = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: C2RustUnnamed_0 = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: C2RustUnnamed_0 = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: C2RustUnnamed_0 = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: C2RustUnnamed_0 = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: C2RustUnnamed_0 = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: C2RustUnnamed_0 = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: C2RustUnnamed_0 = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: C2RustUnnamed_0 = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: C2RustUnnamed_0 = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: C2RustUnnamed_0 = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: C2RustUnnamed_0 = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: C2RustUnnamed_0 = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: C2RustUnnamed_0 = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: C2RustUnnamed_0 = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: C2RustUnnamed_0 = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: C2RustUnnamed_0 = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: C2RustUnnamed_0 = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: C2RustUnnamed_0 = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: C2RustUnnamed_0 = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: C2RustUnnamed_0 = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: C2RustUnnamed_0 = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: C2RustUnnamed_0 = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: C2RustUnnamed_0 = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: C2RustUnnamed_0 = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: C2RustUnnamed_0 = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: C2RustUnnamed_0 = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: C2RustUnnamed_0 = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: C2RustUnnamed_0 = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: C2RustUnnamed_0 = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: C2RustUnnamed_0 = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: C2RustUnnamed_0 = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: C2RustUnnamed_0 = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: C2RustUnnamed_0 = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: C2RustUnnamed_0 = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: C2RustUnnamed_0 = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: C2RustUnnamed_0 = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: C2RustUnnamed_0 = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: C2RustUnnamed_0 = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: C2RustUnnamed_0 = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: C2RustUnnamed_0 = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: C2RustUnnamed_0 = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: C2RustUnnamed_0 = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: C2RustUnnamed_0 = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: C2RustUnnamed_0 = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: C2RustUnnamed_0 = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: C2RustUnnamed_0 = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: C2RustUnnamed_0 = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: C2RustUnnamed_0 = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: C2RustUnnamed_0 = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: C2RustUnnamed_0 = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: C2RustUnnamed_0 = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: C2RustUnnamed_0 = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: C2RustUnnamed_0 = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: C2RustUnnamed_0 = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: C2RustUnnamed_0 = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: C2RustUnnamed_0 = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: C2RustUnnamed_0 = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: C2RustUnnamed_0 = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: C2RustUnnamed_0 = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: C2RustUnnamed_0 = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: C2RustUnnamed_0 = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: C2RustUnnamed_0 = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: C2RustUnnamed_0 = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: C2RustUnnamed_0 = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: C2RustUnnamed_0 = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: C2RustUnnamed_0 = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: C2RustUnnamed_0 = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: C2RustUnnamed_0 = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: C2RustUnnamed_0 = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: C2RustUnnamed_0 = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: C2RustUnnamed_0 = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: C2RustUnnamed_0 = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: C2RustUnnamed_0 = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: C2RustUnnamed_0 = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: C2RustUnnamed_0 = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: C2RustUnnamed_0 = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: C2RustUnnamed_0 = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: C2RustUnnamed_0 = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: C2RustUnnamed_0 = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: C2RustUnnamed_0 = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: C2RustUnnamed_0 = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: C2RustUnnamed_0 = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: C2RustUnnamed_0 = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: C2RustUnnamed_0 = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: C2RustUnnamed_0 = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: C2RustUnnamed_0 = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: C2RustUnnamed_0 = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: C2RustUnnamed_0 = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: C2RustUnnamed_0 = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: C2RustUnnamed_0 = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: C2RustUnnamed_0 = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: C2RustUnnamed_0 = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: C2RustUnnamed_0 = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: C2RustUnnamed_0 = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: C2RustUnnamed_0 = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: C2RustUnnamed_0 = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: C2RustUnnamed_0 = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: C2RustUnnamed_0 = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: C2RustUnnamed_0 = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: C2RustUnnamed_0 = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: C2RustUnnamed_0 = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: C2RustUnnamed_0 = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: C2RustUnnamed_0 = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: C2RustUnnamed_0 = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: C2RustUnnamed_0 = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: C2RustUnnamed_0 = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: C2RustUnnamed_0 = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: C2RustUnnamed_0 = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: C2RustUnnamed_0 = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: C2RustUnnamed_0 = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: C2RustUnnamed_0 = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: C2RustUnnamed_0 = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: C2RustUnnamed_0 = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: C2RustUnnamed_0 = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: C2RustUnnamed_0 = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: C2RustUnnamed_0 = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: C2RustUnnamed_0 = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: C2RustUnnamed_0 = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: C2RustUnnamed_0 = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: C2RustUnnamed_0 = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: C2RustUnnamed_0 = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: C2RustUnnamed_0 = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: C2RustUnnamed_0 = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: C2RustUnnamed_0 = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: C2RustUnnamed_0 = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: C2RustUnnamed_0 = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: C2RustUnnamed_0 = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: C2RustUnnamed_0 = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: C2RustUnnamed_0 = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: C2RustUnnamed_0 = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: C2RustUnnamed_0 = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: C2RustUnnamed_0 = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: C2RustUnnamed_0 = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: C2RustUnnamed_0 = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: C2RustUnnamed_0 = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: C2RustUnnamed_0 = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: C2RustUnnamed_0 = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: C2RustUnnamed_0 = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: C2RustUnnamed_0 = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: C2RustUnnamed_0 = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: C2RustUnnamed_0 = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: C2RustUnnamed_0 = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: C2RustUnnamed_0 = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: C2RustUnnamed_0 = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: C2RustUnnamed_0 = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: C2RustUnnamed_0 = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: C2RustUnnamed_0 = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: C2RustUnnamed_0 = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: C2RustUnnamed_0 = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: C2RustUnnamed_0 = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: C2RustUnnamed_0 = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: C2RustUnnamed_0 = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: C2RustUnnamed_0 = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: C2RustUnnamed_0 = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: C2RustUnnamed_0 = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: C2RustUnnamed_0 = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: C2RustUnnamed_0 = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: C2RustUnnamed_0 = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: C2RustUnnamed_0 = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: C2RustUnnamed_0 = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: C2RustUnnamed_0 = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: C2RustUnnamed_0 = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: C2RustUnnamed_0 = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: C2RustUnnamed_0 = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: C2RustUnnamed_0 = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: C2RustUnnamed_0 = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: C2RustUnnamed_0 = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: C2RustUnnamed_0 = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: C2RustUnnamed_0 = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: C2RustUnnamed_0 = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: C2RustUnnamed_0 = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: C2RustUnnamed_0 = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: C2RustUnnamed_0 = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: C2RustUnnamed_0 = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: C2RustUnnamed_0 = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: C2RustUnnamed_0 = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: C2RustUnnamed_0 = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: C2RustUnnamed_0 = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: C2RustUnnamed_0 = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: C2RustUnnamed_0 = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: C2RustUnnamed_0 = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: C2RustUnnamed_0 = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: C2RustUnnamed_0 = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: C2RustUnnamed_0 = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: C2RustUnnamed_0 = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: C2RustUnnamed_0 = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: C2RustUnnamed_0 = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: C2RustUnnamed_0 = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: C2RustUnnamed_0 = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: C2RustUnnamed_0 = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: C2RustUnnamed_0 = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: C2RustUnnamed_0 = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: C2RustUnnamed_0 = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: C2RustUnnamed_0 = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: C2RustUnnamed_0 = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: C2RustUnnamed_0 = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: C2RustUnnamed_0 = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: C2RustUnnamed_0 = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: C2RustUnnamed_0 = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: C2RustUnnamed_0 = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: C2RustUnnamed_0 = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: C2RustUnnamed_0 = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: C2RustUnnamed_0 = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: C2RustUnnamed_0 = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: C2RustUnnamed_0 = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: C2RustUnnamed_0 = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: C2RustUnnamed_0 = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: C2RustUnnamed_0 = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: C2RustUnnamed_0 = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: C2RustUnnamed_0 = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: C2RustUnnamed_0 = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: C2RustUnnamed_0 = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: C2RustUnnamed_0 = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: C2RustUnnamed_0 = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: C2RustUnnamed_0 = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: C2RustUnnamed_0 = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: C2RustUnnamed_0 = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: C2RustUnnamed_0 = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: C2RustUnnamed_0 = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: C2RustUnnamed_0 = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: C2RustUnnamed_0 = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: C2RustUnnamed_0 = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: C2RustUnnamed_0 = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: C2RustUnnamed_0 = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: C2RustUnnamed_0 = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: C2RustUnnamed_0 = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: C2RustUnnamed_0 = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: C2RustUnnamed_0 = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: C2RustUnnamed_0 = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: C2RustUnnamed_0 = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: C2RustUnnamed_0 = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: C2RustUnnamed_0 = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: C2RustUnnamed_0 = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: C2RustUnnamed_0 = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: C2RustUnnamed_0 = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: C2RustUnnamed_0 = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: C2RustUnnamed_0 = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: C2RustUnnamed_0 = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: C2RustUnnamed_0 = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: C2RustUnnamed_0 = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: C2RustUnnamed_0 = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: C2RustUnnamed_0 = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: C2RustUnnamed_0 = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: C2RustUnnamed_0 = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: C2RustUnnamed_0 = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: C2RustUnnamed_0 = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: C2RustUnnamed_0 = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: C2RustUnnamed_0 = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: C2RustUnnamed_0 = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: C2RustUnnamed_0 = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: C2RustUnnamed_0 = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: C2RustUnnamed_0 = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: C2RustUnnamed_0 = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: C2RustUnnamed_0 = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: C2RustUnnamed_0 = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: C2RustUnnamed_0 = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: C2RustUnnamed_0 = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: C2RustUnnamed_0 = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: C2RustUnnamed_0 = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: C2RustUnnamed_0 = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: C2RustUnnamed_0 = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: C2RustUnnamed_0 = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: C2RustUnnamed_0 = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: C2RustUnnamed_0 = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: C2RustUnnamed_0 = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: C2RustUnnamed_0 = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: C2RustUnnamed_0 = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: C2RustUnnamed_0 = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: C2RustUnnamed_0 = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: C2RustUnnamed_0 = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: C2RustUnnamed_0 = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: C2RustUnnamed_0 = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: C2RustUnnamed_0 = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: C2RustUnnamed_0 = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: C2RustUnnamed_0 = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: C2RustUnnamed_0 = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: C2RustUnnamed_0 = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: C2RustUnnamed_0 = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: C2RustUnnamed_0 = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: C2RustUnnamed_0 = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: C2RustUnnamed_0 = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: C2RustUnnamed_0 = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: C2RustUnnamed_0 = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: C2RustUnnamed_0 = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: C2RustUnnamed_0 = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: C2RustUnnamed_0 = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: C2RustUnnamed_0 = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: C2RustUnnamed_0 = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: C2RustUnnamed_0 = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: C2RustUnnamed_0 = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: C2RustUnnamed_0 = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: C2RustUnnamed_0 = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: C2RustUnnamed_0 = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: C2RustUnnamed_0 = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: C2RustUnnamed_0 = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: C2RustUnnamed_0 = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: C2RustUnnamed_0 = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: C2RustUnnamed_0 = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: C2RustUnnamed_0 = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: C2RustUnnamed_0 = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: C2RustUnnamed_0 = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: C2RustUnnamed_0 = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: C2RustUnnamed_0 = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: C2RustUnnamed_0 = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: C2RustUnnamed_0 = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: C2RustUnnamed_0 = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: C2RustUnnamed_0 = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: C2RustUnnamed_0 = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: C2RustUnnamed_0 = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: C2RustUnnamed_0 = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: C2RustUnnamed_0 = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: C2RustUnnamed_0 = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: C2RustUnnamed_0 = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: C2RustUnnamed_0 = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: C2RustUnnamed_0 = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: C2RustUnnamed_0 = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: C2RustUnnamed_0 = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: C2RustUnnamed_0 = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: C2RustUnnamed_0 = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: C2RustUnnamed_0 = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: C2RustUnnamed_0 = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: C2RustUnnamed_0 = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: C2RustUnnamed_0 = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: C2RustUnnamed_0 = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: C2RustUnnamed_0 = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: C2RustUnnamed_0 = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: C2RustUnnamed_0 = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: C2RustUnnamed_0 = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: C2RustUnnamed_0 = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: C2RustUnnamed_0 = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: C2RustUnnamed_0 = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: C2RustUnnamed_0 = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: C2RustUnnamed_0 = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: C2RustUnnamed_0 = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: C2RustUnnamed_0 = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: C2RustUnnamed_0 = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: C2RustUnnamed_0 = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: C2RustUnnamed_0 = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: C2RustUnnamed_0 = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: C2RustUnnamed_0 = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: C2RustUnnamed_0 = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: C2RustUnnamed_0 = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: C2RustUnnamed_0 = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: C2RustUnnamed_0 = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: C2RustUnnamed_0 = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: C2RustUnnamed_0 = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: C2RustUnnamed_0 = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: C2RustUnnamed_0 = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: C2RustUnnamed_0 = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: C2RustUnnamed_0 = 1600;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: C2RustUnnamed_0 = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: C2RustUnnamed_0 = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: C2RustUnnamed_0 = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: C2RustUnnamed_0 = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: C2RustUnnamed_0 = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: C2RustUnnamed_0 = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: C2RustUnnamed_0 = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: C2RustUnnamed_0 = 1549;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: C2RustUnnamed_0 = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: C2RustUnnamed_0 = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: C2RustUnnamed_0 = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: C2RustUnnamed_0 = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: C2RustUnnamed_0 = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: C2RustUnnamed_0 = 1543;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: C2RustUnnamed_0 = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: C2RustUnnamed_0 = 1541;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: C2RustUnnamed_0 = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: C2RustUnnamed_0 = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: C2RustUnnamed_0 = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: C2RustUnnamed_0 = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: C2RustUnnamed_0 = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: C2RustUnnamed_0 = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: C2RustUnnamed_0 = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: C2RustUnnamed_0 = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: C2RustUnnamed_0 = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: C2RustUnnamed_0 = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: C2RustUnnamed_0 = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: C2RustUnnamed_0 = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: C2RustUnnamed_0 = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: C2RustUnnamed_0 = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: C2RustUnnamed_0 = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: C2RustUnnamed_0 = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: C2RustUnnamed_0 = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: C2RustUnnamed_0 = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: C2RustUnnamed_0 = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: C2RustUnnamed_0 = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: C2RustUnnamed_0 = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: C2RustUnnamed_0 = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: C2RustUnnamed_0 = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: C2RustUnnamed_0 = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: C2RustUnnamed_0 = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: C2RustUnnamed_0 = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: C2RustUnnamed_0 = 1514;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: C2RustUnnamed_0 = 1513;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: C2RustUnnamed_0 = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: C2RustUnnamed_0 = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: C2RustUnnamed_0 = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: C2RustUnnamed_0 = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: C2RustUnnamed_0 = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: C2RustUnnamed_0 = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: C2RustUnnamed_0 = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: C2RustUnnamed_0 = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: C2RustUnnamed_0 = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: C2RustUnnamed_0 = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: C2RustUnnamed_0 = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: C2RustUnnamed_0 = 1501;
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: C2RustUnnamed_0 = 1500;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: C2RustUnnamed_0 = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_0 = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_0 = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_0 = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_0 = 1400;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: C2RustUnnamed_0 = 1303;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: C2RustUnnamed_0 = 1302;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: C2RustUnnamed_0 = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: C2RustUnnamed_0 = 1300;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_0 = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: C2RustUnnamed_0 = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_0 = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_0 = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: C2RustUnnamed_0 = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: C2RustUnnamed_0 = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: C2RustUnnamed_0 = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_0 = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_0 = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: C2RustUnnamed_0 = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: C2RustUnnamed_0 = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: C2RustUnnamed_0 = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_0 = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: C2RustUnnamed_0 = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: C2RustUnnamed_0 = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_0 = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_0 = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_0 = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: C2RustUnnamed_0 = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_0 = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: C2RustUnnamed_0 = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: C2RustUnnamed_0 = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: C2RustUnnamed_0 = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: C2RustUnnamed_0 = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: C2RustUnnamed_0 = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: C2RustUnnamed_0 = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: C2RustUnnamed_0 = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: C2RustUnnamed_0 = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: C2RustUnnamed_0 = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: C2RustUnnamed_0 = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: C2RustUnnamed_0 = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: C2RustUnnamed_0 = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: C2RustUnnamed_0 = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: C2RustUnnamed_0 = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: C2RustUnnamed_0 = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: C2RustUnnamed_0 = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: C2RustUnnamed_0 = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: C2RustUnnamed_0 = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: C2RustUnnamed_0 = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: C2RustUnnamed_0 = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: C2RustUnnamed_0 = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: C2RustUnnamed_0 = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: C2RustUnnamed_0 = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: C2RustUnnamed_0 = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: C2RustUnnamed_0 = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: C2RustUnnamed_0 = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: C2RustUnnamed_0 = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: C2RustUnnamed_0 = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: C2RustUnnamed_0 = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: C2RustUnnamed_0 = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: C2RustUnnamed_0 = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: C2RustUnnamed_0 = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: C2RustUnnamed_0 = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: C2RustUnnamed_0 = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: C2RustUnnamed_0 = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: C2RustUnnamed_0 = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: C2RustUnnamed_0 = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: C2RustUnnamed_0 = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: C2RustUnnamed_0 = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: C2RustUnnamed_0 = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: C2RustUnnamed_0 = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: C2RustUnnamed_0 = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: C2RustUnnamed_0 = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: C2RustUnnamed_0 = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: C2RustUnnamed_0 = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: C2RustUnnamed_0 = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: C2RustUnnamed_0 = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: C2RustUnnamed_0 = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: C2RustUnnamed_0 = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: C2RustUnnamed_0 = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: C2RustUnnamed_0 = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: C2RustUnnamed_0 = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: C2RustUnnamed_0 = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: C2RustUnnamed_0 = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: C2RustUnnamed_0 = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: C2RustUnnamed_0 = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: C2RustUnnamed_0 = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: C2RustUnnamed_0 = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: C2RustUnnamed_0 = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: C2RustUnnamed_0 = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: C2RustUnnamed_0 = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: C2RustUnnamed_0 = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: C2RustUnnamed_0 = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: C2RustUnnamed_0 = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: C2RustUnnamed_0 = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: C2RustUnnamed_0 = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: C2RustUnnamed_0 = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: C2RustUnnamed_0 = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: C2RustUnnamed_0 = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: C2RustUnnamed_0 = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: C2RustUnnamed_0 = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: C2RustUnnamed_0 = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: C2RustUnnamed_0 = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: C2RustUnnamed_0 = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: C2RustUnnamed_0 = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: C2RustUnnamed_0 = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: C2RustUnnamed_0 = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: C2RustUnnamed_0 = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: C2RustUnnamed_0 = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: C2RustUnnamed_0 = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: C2RustUnnamed_0 = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: C2RustUnnamed_0 = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: C2RustUnnamed_0 = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: C2RustUnnamed_0 = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: C2RustUnnamed_0 = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: C2RustUnnamed_0 = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: C2RustUnnamed_0 = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: C2RustUnnamed_0 = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: C2RustUnnamed_0 = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: C2RustUnnamed_0 = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: C2RustUnnamed_0 = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: C2RustUnnamed_0 = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: C2RustUnnamed_0 = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: C2RustUnnamed_0 = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: C2RustUnnamed_0 = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: C2RustUnnamed_0 = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: C2RustUnnamed_0 = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: C2RustUnnamed_0 = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: C2RustUnnamed_0 = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: C2RustUnnamed_0 = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: C2RustUnnamed_0 = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: C2RustUnnamed_0 = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: C2RustUnnamed_0 = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: C2RustUnnamed_0 = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: C2RustUnnamed_0 = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: C2RustUnnamed_0 = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: C2RustUnnamed_0 = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: C2RustUnnamed_0 = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: C2RustUnnamed_0 = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: C2RustUnnamed_0 = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: C2RustUnnamed_0 = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: C2RustUnnamed_0 = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: C2RustUnnamed_0 = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: C2RustUnnamed_0 = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: C2RustUnnamed_0 = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: C2RustUnnamed_0 = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: C2RustUnnamed_0 = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: C2RustUnnamed_0 = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: C2RustUnnamed_0 = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: C2RustUnnamed_0 = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: C2RustUnnamed_0 = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: C2RustUnnamed_0 = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: C2RustUnnamed_0 = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: C2RustUnnamed_0 = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: C2RustUnnamed_0 = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: C2RustUnnamed_0 = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: C2RustUnnamed_0 = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: C2RustUnnamed_0 = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: C2RustUnnamed_0 = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: C2RustUnnamed_0 = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: C2RustUnnamed_0 = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: C2RustUnnamed_0 = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: C2RustUnnamed_0 = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: C2RustUnnamed_0 = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: C2RustUnnamed_0 = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: C2RustUnnamed_0 = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: C2RustUnnamed_0 = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: C2RustUnnamed_0 = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: C2RustUnnamed_0 = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: C2RustUnnamed_0 = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: C2RustUnnamed_0 = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: C2RustUnnamed_0 = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: C2RustUnnamed_0 = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: C2RustUnnamed_0 = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: C2RustUnnamed_0 = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: C2RustUnnamed_0 = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: C2RustUnnamed_0 = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: C2RustUnnamed_0 = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: C2RustUnnamed_0 = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: C2RustUnnamed_0 = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: C2RustUnnamed_0 = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: C2RustUnnamed_0 = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: C2RustUnnamed_0 = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: C2RustUnnamed_0 = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: C2RustUnnamed_0 = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: C2RustUnnamed_0 = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: C2RustUnnamed_0 = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: C2RustUnnamed_0 = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: C2RustUnnamed_0 = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: C2RustUnnamed_0 = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: C2RustUnnamed_0 = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: C2RustUnnamed_0 = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: C2RustUnnamed_0 = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: C2RustUnnamed_0 = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: C2RustUnnamed_0 = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: C2RustUnnamed_0 = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: C2RustUnnamed_0 = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: C2RustUnnamed_0 = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: C2RustUnnamed_0 = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: C2RustUnnamed_0 = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: C2RustUnnamed_0 = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: C2RustUnnamed_0 = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: C2RustUnnamed_0 = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: C2RustUnnamed_0 = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: C2RustUnnamed_0 = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: C2RustUnnamed_0 = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: C2RustUnnamed_0 = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: C2RustUnnamed_0 = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: C2RustUnnamed_0 = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: C2RustUnnamed_0 = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: C2RustUnnamed_0 = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: C2RustUnnamed_0 = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: C2RustUnnamed_0 = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: C2RustUnnamed_0 = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: C2RustUnnamed_0 = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: C2RustUnnamed_0 = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: C2RustUnnamed_0 = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: C2RustUnnamed_0 = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: C2RustUnnamed_0 = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: C2RustUnnamed_0 = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: C2RustUnnamed_0 = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: C2RustUnnamed_0 = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: C2RustUnnamed_0 = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: C2RustUnnamed_0 = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: C2RustUnnamed_0 = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: C2RustUnnamed_0 = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: C2RustUnnamed_0 = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: C2RustUnnamed_0 = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: C2RustUnnamed_0 = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: C2RustUnnamed_0 = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: C2RustUnnamed_0 = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: C2RustUnnamed_0 = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: C2RustUnnamed_0 = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: C2RustUnnamed_0 = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: C2RustUnnamed_0 = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: C2RustUnnamed_0 = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: C2RustUnnamed_0 = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: C2RustUnnamed_0 = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: C2RustUnnamed_0 = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: C2RustUnnamed_0 = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: C2RustUnnamed_0 = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: C2RustUnnamed_0 = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: C2RustUnnamed_0 = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: C2RustUnnamed_0 = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: C2RustUnnamed_0 = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: C2RustUnnamed_0 = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: C2RustUnnamed_0 = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: C2RustUnnamed_0 = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: C2RustUnnamed_0 = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: C2RustUnnamed_0 = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: C2RustUnnamed_0 = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: C2RustUnnamed_0 = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: C2RustUnnamed_0 = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: C2RustUnnamed_0 = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: C2RustUnnamed_0 = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: C2RustUnnamed_0 = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: C2RustUnnamed_0 = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: C2RustUnnamed_0 = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: C2RustUnnamed_0 = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: C2RustUnnamed_0 = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: C2RustUnnamed_0 = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: C2RustUnnamed_0 = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: C2RustUnnamed_0 = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: C2RustUnnamed_0 = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: C2RustUnnamed_0 = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: C2RustUnnamed_0 = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: C2RustUnnamed_0 = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: C2RustUnnamed_0 = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: C2RustUnnamed_0 = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: C2RustUnnamed_0 = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: C2RustUnnamed_0 = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: C2RustUnnamed_0 = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: C2RustUnnamed_0 = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: C2RustUnnamed_0 = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: C2RustUnnamed_0 = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: C2RustUnnamed_0 = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: C2RustUnnamed_0 = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: C2RustUnnamed_0 = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: C2RustUnnamed_0 = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: C2RustUnnamed_0 = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: C2RustUnnamed_0 = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: C2RustUnnamed_0 = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: C2RustUnnamed_0 = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: C2RustUnnamed_0 = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: C2RustUnnamed_0 = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: C2RustUnnamed_0 = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: C2RustUnnamed_0 = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: C2RustUnnamed_0 = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: C2RustUnnamed_0 = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: C2RustUnnamed_0 = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: C2RustUnnamed_0 = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: C2RustUnnamed_0 = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: C2RustUnnamed_0 = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: C2RustUnnamed_0 = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: C2RustUnnamed_0 = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: C2RustUnnamed_0 = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: C2RustUnnamed_0 = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: C2RustUnnamed_0 = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: C2RustUnnamed_0 = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: C2RustUnnamed_0 = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: C2RustUnnamed_0 = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: C2RustUnnamed_0 = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: C2RustUnnamed_0 = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: C2RustUnnamed_0 = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: C2RustUnnamed_0 = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: C2RustUnnamed_0 = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: C2RustUnnamed_0 = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: C2RustUnnamed_0 = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: C2RustUnnamed_0 = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "917:11"]
        pub fn __xmlRaiseError(
            schannel: xmlStructuredErrorFunc,
            channel: xmlGenericErrorFunc,
            data: *mut std::ffi::c_void,
            ctx: *mut std::ffi::c_void,
            node: *mut std::ffi::c_void,
            domain: std::ffi::c_int,
            code: std::ffi::c_int,
            level: xmlErrorLevel,
            file: *const std::ffi::c_char,
            line: std::ffi::c_int,
            str1: *const std::ffi::c_char,
            str2: *const std::ffi::c_char,
            str3: *const std::ffi::c_char,
            int1: std::ffi::c_int,
            col: std::ffi::c_int,
            msg: *const std::ffi::c_char,
            ...
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:17"]
pub mod uri_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "33:8"]
    pub struct _xmlURI {
        pub scheme: *mut std::ffi::c_char,
        pub opaque: *mut std::ffi::c_char,
        pub authority: *mut std::ffi::c_char,
        pub server: *mut std::ffi::c_char,
        pub user: *mut std::ffi::c_char,
        pub port: std::ffi::c_int,
        pub path: *mut std::ffi::c_char,
        pub query: *mut std::ffi::c_char,
        pub fragment: *mut std::ffi::c_char,
        pub cleanup: std::ffi::c_int,
        pub query_raw: *mut std::ffi::c_char,
    }
    #[c2rust::src_loc = "31:1"]
    pub type xmlURI = _xmlURI;
    #[c2rust::src_loc = "32:1"]
    pub type xmlURIPtr = *mut xmlURI;
}
#[c2rust::header_src = "/usr/include/stdio.h:12"]
pub mod stdio_h {
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "357:1"]
        pub fn fprintf(
            __stream: *mut FILE,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:14"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:16"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "251:25"]
        pub static mut xmlMemStrdup: xmlStrdupFunc;
    }
}
pub use self::__stddef_size_t_h::size_t;
use self::globals_h::{xmlFree, xmlMalloc, xmlMallocAtomic, xmlMemStrdup, xmlRealloc};
use self::stdio_h::{fprintf, snprintf};
use self::string_h::{memcpy, memset, strlen};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::types_h::{__off64_t, __off_t};
pub use self::uri_h::{_xmlURI, xmlURI, xmlURIPtr};
pub use self::xmlerror_h::{
    C2RustUnnamed_0, __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr,
    xmlGenericErrorFunc, xmlStructuredErrorFunc, C2RustUnnamed, XML_BUF_OVERFLOW,
    XML_C14N_CREATE_CTXT, XML_C14N_CREATE_STACK, XML_C14N_INVALID_NODE,
    XML_C14N_RELATIVE_NAMESPACE, XML_C14N_REQUIRES_UTF8, XML_C14N_UNKNOW_NODE,
    XML_CATALOG_ENTRY_BROKEN, XML_CATALOG_MISSING_ATTR, XML_CATALOG_NOT_CATALOG,
    XML_CATALOG_PREFER_VALUE, XML_CATALOG_RECURSION, XML_CHECK_ENTITY_TYPE,
    XML_CHECK_FOUND_ATTRIBUTE, XML_CHECK_FOUND_CDATA, XML_CHECK_FOUND_COMMENT,
    XML_CHECK_FOUND_DOCTYPE, XML_CHECK_FOUND_ELEMENT, XML_CHECK_FOUND_ENTITY,
    XML_CHECK_FOUND_ENTITYREF, XML_CHECK_FOUND_FRAGMENT, XML_CHECK_FOUND_NOTATION,
    XML_CHECK_FOUND_PI, XML_CHECK_FOUND_TEXT, XML_CHECK_NAME_NOT_NULL, XML_CHECK_NOT_ATTR,
    XML_CHECK_NOT_ATTR_DECL, XML_CHECK_NOT_DTD, XML_CHECK_NOT_ELEM_DECL, XML_CHECK_NOT_ENTITY_DECL,
    XML_CHECK_NOT_NCNAME, XML_CHECK_NOT_NS_DECL, XML_CHECK_NOT_UTF8, XML_CHECK_NO_DICT,
    XML_CHECK_NO_DOC, XML_CHECK_NO_ELEM, XML_CHECK_NO_HREF, XML_CHECK_NO_NAME, XML_CHECK_NO_NEXT,
    XML_CHECK_NO_PARENT, XML_CHECK_NO_PREV, XML_CHECK_NS_ANCESTOR, XML_CHECK_NS_SCOPE,
    XML_CHECK_OUTSIDE_DICT, XML_CHECK_UNKNOWN_NODE, XML_CHECK_WRONG_DOC, XML_CHECK_WRONG_NAME,
    XML_CHECK_WRONG_NEXT, XML_CHECK_WRONG_PARENT, XML_CHECK_WRONG_PREV, XML_DTD_ATTRIBUTE_DEFAULT,
    XML_DTD_ATTRIBUTE_REDEFINED, XML_DTD_ATTRIBUTE_VALUE, XML_DTD_CONTENT_ERROR,
    XML_DTD_CONTENT_MODEL, XML_DTD_CONTENT_NOT_DETERMINIST, XML_DTD_DIFFERENT_PREFIX,
    XML_DTD_DUP_TOKEN, XML_DTD_ELEM_DEFAULT_NAMESPACE, XML_DTD_ELEM_NAMESPACE,
    XML_DTD_ELEM_REDEFINED, XML_DTD_EMPTY_NOTATION, XML_DTD_ENTITY_TYPE, XML_DTD_ID_FIXED,
    XML_DTD_ID_REDEFINED, XML_DTD_ID_SUBSET, XML_DTD_INVALID_CHILD, XML_DTD_INVALID_DEFAULT,
    XML_DTD_LOAD_ERROR, XML_DTD_MISSING_ATTRIBUTE, XML_DTD_MIXED_CORRUPT, XML_DTD_MULTIPLE_ID,
    XML_DTD_NOTATION_REDEFINED, XML_DTD_NOTATION_VALUE, XML_DTD_NOT_EMPTY, XML_DTD_NOT_PCDATA,
    XML_DTD_NOT_STANDALONE, XML_DTD_NO_DOC, XML_DTD_NO_DTD, XML_DTD_NO_ELEM_NAME,
    XML_DTD_NO_PREFIX, XML_DTD_NO_ROOT, XML_DTD_ROOT_NAME, XML_DTD_STANDALONE_DEFAULTED,
    XML_DTD_STANDALONE_WHITE_SPACE, XML_DTD_UNKNOWN_ATTRIBUTE, XML_DTD_UNKNOWN_ELEM,
    XML_DTD_UNKNOWN_ENTITY, XML_DTD_UNKNOWN_ID, XML_DTD_UNKNOWN_NOTATION, XML_DTD_XMLID_TYPE,
    XML_DTD_XMLID_VALUE, XML_ERR_ATTLIST_NOT_FINISHED, XML_ERR_ATTLIST_NOT_STARTED,
    XML_ERR_ATTRIBUTE_NOT_FINISHED, XML_ERR_ATTRIBUTE_NOT_STARTED, XML_ERR_ATTRIBUTE_REDEFINED,
    XML_ERR_ATTRIBUTE_WITHOUT_VALUE, XML_ERR_CDATA_NOT_FINISHED, XML_ERR_CHARREF_AT_EOF,
    XML_ERR_CHARREF_IN_DTD, XML_ERR_CHARREF_IN_EPILOG, XML_ERR_CHARREF_IN_PROLOG,
    XML_ERR_COMMENT_NOT_FINISHED, XML_ERR_CONDSEC_INVALID, XML_ERR_CONDSEC_INVALID_KEYWORD,
    XML_ERR_CONDSEC_NOT_FINISHED, XML_ERR_CONDSEC_NOT_STARTED, XML_ERR_DOCTYPE_NOT_FINISHED,
    XML_ERR_DOCUMENT_EMPTY, XML_ERR_DOCUMENT_END, XML_ERR_DOCUMENT_START,
    XML_ERR_ELEMCONTENT_NOT_FINISHED, XML_ERR_ELEMCONTENT_NOT_STARTED, XML_ERR_ENCODING_NAME,
    XML_ERR_ENTITYREF_AT_EOF, XML_ERR_ENTITYREF_IN_DTD, XML_ERR_ENTITYREF_IN_EPILOG,
    XML_ERR_ENTITYREF_IN_PROLOG, XML_ERR_ENTITYREF_NO_NAME, XML_ERR_ENTITYREF_SEMICOL_MISSING,
    XML_ERR_ENTITY_BOUNDARY, XML_ERR_ENTITY_CHAR_ERROR, XML_ERR_ENTITY_IS_EXTERNAL,
    XML_ERR_ENTITY_IS_PARAMETER, XML_ERR_ENTITY_LOOP, XML_ERR_ENTITY_NOT_FINISHED,
    XML_ERR_ENTITY_NOT_STARTED, XML_ERR_ENTITY_PE_INTERNAL, XML_ERR_ENTITY_PROCESSING,
    XML_ERR_EQUAL_REQUIRED, XML_ERR_ERROR, XML_ERR_EXTRA_CONTENT, XML_ERR_EXT_ENTITY_STANDALONE,
    XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_FATAL, XML_ERR_GT_REQUIRED, XML_ERR_HYPHEN_IN_COMMENT,
    XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR, XML_ERR_INVALID_CHARREF,
    XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING, XML_ERR_INVALID_HEX_CHARREF,
    XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED, XML_ERR_LITERAL_NOT_STARTED,
    XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE, XML_ERR_LT_REQUIRED,
    XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING, XML_ERR_MIXED_NOT_FINISHED,
    XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED, XML_ERR_NAME_TOO_LONG,
    XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NONE, XML_ERR_NOTATION_NOT_FINISHED,
    XML_ERR_NOTATION_NOT_STARTED, XML_ERR_NOTATION_PROCESSING, XML_ERR_NOT_STANDALONE,
    XML_ERR_NOT_WELL_BALANCED, XML_ERR_NO_DTD, XML_ERR_NO_MEMORY, XML_ERR_NS_DECL_ERROR,
    XML_ERR_OK, XML_ERR_PCDATA_REQUIRED, XML_ERR_PEREF_AT_EOF, XML_ERR_PEREF_IN_EPILOG,
    XML_ERR_PEREF_IN_INT_SUBSET, XML_ERR_PEREF_IN_PROLOG, XML_ERR_PEREF_NO_NAME,
    XML_ERR_PEREF_SEMICOL_MISSING, XML_ERR_PI_NOT_FINISHED, XML_ERR_PI_NOT_STARTED,
    XML_ERR_PUBID_REQUIRED, XML_ERR_RESERVED_XML_NAME, XML_ERR_SEPARATOR_REQUIRED,
    XML_ERR_SPACE_REQUIRED, XML_ERR_STANDALONE_VALUE, XML_ERR_STRING_NOT_CLOSED,
    XML_ERR_STRING_NOT_STARTED, XML_ERR_TAG_NAME_MISMATCH, XML_ERR_TAG_NOT_FINISHED,
    XML_ERR_UNDECLARED_ENTITY, XML_ERR_UNKNOWN_ENCODING, XML_ERR_UNKNOWN_VERSION,
    XML_ERR_UNPARSED_ENTITY, XML_ERR_UNSUPPORTED_ENCODING, XML_ERR_URI_FRAGMENT,
    XML_ERR_URI_REQUIRED, XML_ERR_USER_STOP, XML_ERR_VALUE_REQUIRED, XML_ERR_VERSION_MISMATCH,
    XML_ERR_VERSION_MISSING, XML_ERR_WARNING, XML_ERR_XMLDECL_NOT_FINISHED,
    XML_ERR_XMLDECL_NOT_STARTED, XML_FROM_BUFFER, XML_FROM_C14N, XML_FROM_CATALOG, XML_FROM_CHECK,
    XML_FROM_DATATYPE, XML_FROM_DTD, XML_FROM_FTP, XML_FROM_HTML, XML_FROM_HTTP, XML_FROM_I18N,
    XML_FROM_IO, XML_FROM_MEMORY, XML_FROM_MODULE, XML_FROM_NAMESPACE, XML_FROM_NONE,
    XML_FROM_OUTPUT, XML_FROM_PARSER, XML_FROM_REGEXP, XML_FROM_RELAXNGP, XML_FROM_RELAXNGV,
    XML_FROM_SCHEMASP, XML_FROM_SCHEMASV, XML_FROM_SCHEMATRONV, XML_FROM_TREE, XML_FROM_URI,
    XML_FROM_VALID, XML_FROM_WRITER, XML_FROM_XINCLUDE, XML_FROM_XPATH, XML_FROM_XPOINTER,
    XML_FROM_XSLT, XML_FTP_ACCNT, XML_FTP_EPSV_ANSWER, XML_FTP_PASV_ANSWER, XML_FTP_URL_SYNTAX,
    XML_HTML_STRUCURE_ERROR, XML_HTML_UNKNOWN_TAG, XML_HTTP_UNKNOWN_HOST, XML_HTTP_URL_SYNTAX,
    XML_HTTP_USE_IP, XML_I18N_CONV_FAILED, XML_I18N_EXCESS_HANDLER, XML_I18N_NO_HANDLER,
    XML_I18N_NO_NAME, XML_I18N_NO_OUTPUT, XML_IO_BUFFER_FULL, XML_IO_EACCES, XML_IO_EADDRINUSE,
    XML_IO_EAFNOSUPPORT, XML_IO_EAGAIN, XML_IO_EALREADY, XML_IO_EBADF, XML_IO_EBADMSG,
    XML_IO_EBUSY, XML_IO_ECANCELED, XML_IO_ECHILD, XML_IO_ECONNREFUSED, XML_IO_EDEADLK,
    XML_IO_EDOM, XML_IO_EEXIST, XML_IO_EFAULT, XML_IO_EFBIG, XML_IO_EINPROGRESS, XML_IO_EINTR,
    XML_IO_EINVAL, XML_IO_EIO, XML_IO_EISCONN, XML_IO_EISDIR, XML_IO_EMFILE, XML_IO_EMLINK,
    XML_IO_EMSGSIZE, XML_IO_ENAMETOOLONG, XML_IO_ENCODER, XML_IO_ENETUNREACH, XML_IO_ENFILE,
    XML_IO_ENODEV, XML_IO_ENOENT, XML_IO_ENOEXEC, XML_IO_ENOLCK, XML_IO_ENOMEM, XML_IO_ENOSPC,
    XML_IO_ENOSYS, XML_IO_ENOTDIR, XML_IO_ENOTEMPTY, XML_IO_ENOTSOCK, XML_IO_ENOTSUP,
    XML_IO_ENOTTY, XML_IO_ENXIO, XML_IO_EPERM, XML_IO_EPIPE, XML_IO_ERANGE, XML_IO_EROFS,
    XML_IO_ESPIPE, XML_IO_ESRCH, XML_IO_ETIMEDOUT, XML_IO_EXDEV, XML_IO_FLUSH, XML_IO_LOAD_ERROR,
    XML_IO_NETWORK_ATTEMPT, XML_IO_NO_INPUT, XML_IO_UNKNOWN, XML_IO_WRITE, XML_MODULE_CLOSE,
    XML_MODULE_OPEN, XML_NS_ERR_ATTRIBUTE_REDEFINED, XML_NS_ERR_COLON, XML_NS_ERR_EMPTY,
    XML_NS_ERR_QNAME, XML_NS_ERR_UNDEFINED_NAMESPACE, XML_NS_ERR_XML_NAMESPACE,
    XML_REGEXP_COMPILE_ERROR, XML_RNGP_ANYNAME_ATTR_ANCESTOR, XML_RNGP_ATTRIBUTE_CHILDREN,
    XML_RNGP_ATTRIBUTE_CONTENT, XML_RNGP_ATTRIBUTE_EMPTY, XML_RNGP_ATTRIBUTE_NOOP,
    XML_RNGP_ATTR_CONFLICT, XML_RNGP_CHOICE_CONTENT, XML_RNGP_CHOICE_EMPTY,
    XML_RNGP_CREATE_FAILURE, XML_RNGP_DATA_CONTENT, XML_RNGP_DEFINE_CREATE_FAILED,
    XML_RNGP_DEFINE_EMPTY, XML_RNGP_DEFINE_MISSING, XML_RNGP_DEFINE_NAME_MISSING,
    XML_RNGP_DEF_CHOICE_AND_INTERLEAVE, XML_RNGP_ELEMENT_CONTENT, XML_RNGP_ELEMENT_EMPTY,
    XML_RNGP_ELEMENT_NAME, XML_RNGP_ELEMENT_NO_CONTENT, XML_RNGP_ELEM_CONTENT_EMPTY,
    XML_RNGP_ELEM_CONTENT_ERROR, XML_RNGP_ELEM_TEXT_CONFLICT, XML_RNGP_EMPTY,
    XML_RNGP_EMPTY_CONSTRUCT, XML_RNGP_EMPTY_CONTENT, XML_RNGP_EMPTY_NOT_EMPTY,
    XML_RNGP_ERROR_TYPE_LIB, XML_RNGP_EXCEPT_EMPTY, XML_RNGP_EXCEPT_MISSING,
    XML_RNGP_EXCEPT_MULTIPLE, XML_RNGP_EXCEPT_NO_CONTENT, XML_RNGP_EXTERNALREF_EMTPY,
    XML_RNGP_EXTERNALREF_RECURSE, XML_RNGP_EXTERNAL_REF_FAILURE, XML_RNGP_FORBIDDEN_ATTRIBUTE,
    XML_RNGP_FOREIGN_ELEMENT, XML_RNGP_GRAMMAR_CONTENT, XML_RNGP_GRAMMAR_EMPTY,
    XML_RNGP_GRAMMAR_MISSING, XML_RNGP_GRAMMAR_NO_START, XML_RNGP_GROUP_ATTR_CONFLICT,
    XML_RNGP_HREF_ERROR, XML_RNGP_INCLUDE_EMPTY, XML_RNGP_INCLUDE_FAILURE,
    XML_RNGP_INCLUDE_RECURSE, XML_RNGP_INTERLEAVE_ADD, XML_RNGP_INTERLEAVE_CREATE_FAILED,
    XML_RNGP_INTERLEAVE_EMPTY, XML_RNGP_INTERLEAVE_NO_CONTENT, XML_RNGP_INVALID_DEFINE_NAME,
    XML_RNGP_INVALID_URI, XML_RNGP_INVALID_VALUE, XML_RNGP_MISSING_HREF, XML_RNGP_NAME_MISSING,
    XML_RNGP_NEED_COMBINE, XML_RNGP_NOTALLOWED_NOT_EMPTY, XML_RNGP_NSNAME_ATTR_ANCESTOR,
    XML_RNGP_NSNAME_NO_NS, XML_RNGP_PARAM_FORBIDDEN, XML_RNGP_PARAM_NAME_MISSING,
    XML_RNGP_PARENTREF_CREATE_FAILED, XML_RNGP_PARENTREF_NAME_INVALID,
    XML_RNGP_PARENTREF_NOT_EMPTY, XML_RNGP_PARENTREF_NO_NAME, XML_RNGP_PARENTREF_NO_PARENT,
    XML_RNGP_PARSE_ERROR, XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME, XML_RNGP_PAT_ATTR_ATTR,
    XML_RNGP_PAT_ATTR_ELEM, XML_RNGP_PAT_DATA_EXCEPT_ATTR, XML_RNGP_PAT_DATA_EXCEPT_ELEM,
    XML_RNGP_PAT_DATA_EXCEPT_EMPTY, XML_RNGP_PAT_DATA_EXCEPT_GROUP,
    XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE, XML_RNGP_PAT_DATA_EXCEPT_LIST,
    XML_RNGP_PAT_DATA_EXCEPT_ONEMORE, XML_RNGP_PAT_DATA_EXCEPT_REF, XML_RNGP_PAT_DATA_EXCEPT_TEXT,
    XML_RNGP_PAT_LIST_ATTR, XML_RNGP_PAT_LIST_ELEM, XML_RNGP_PAT_LIST_INTERLEAVE,
    XML_RNGP_PAT_LIST_LIST, XML_RNGP_PAT_LIST_REF, XML_RNGP_PAT_LIST_TEXT,
    XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME, XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME,
    XML_RNGP_PAT_ONEMORE_GROUP_ATTR, XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR, XML_RNGP_PAT_START_ATTR,
    XML_RNGP_PAT_START_DATA, XML_RNGP_PAT_START_EMPTY, XML_RNGP_PAT_START_GROUP,
    XML_RNGP_PAT_START_INTERLEAVE, XML_RNGP_PAT_START_LIST, XML_RNGP_PAT_START_ONEMORE,
    XML_RNGP_PAT_START_TEXT, XML_RNGP_PAT_START_VALUE, XML_RNGP_PREFIX_UNDEFINED,
    XML_RNGP_REF_CREATE_FAILED, XML_RNGP_REF_CYCLE, XML_RNGP_REF_NAME_INVALID,
    XML_RNGP_REF_NOT_EMPTY, XML_RNGP_REF_NO_DEF, XML_RNGP_REF_NO_NAME,
    XML_RNGP_START_CHOICE_AND_INTERLEAVE, XML_RNGP_START_CONTENT, XML_RNGP_START_EMPTY,
    XML_RNGP_START_MISSING, XML_RNGP_TEXT_EXPECTED, XML_RNGP_TEXT_HAS_CHILD, XML_RNGP_TYPE_MISSING,
    XML_RNGP_TYPE_NOT_FOUND, XML_RNGP_TYPE_VALUE, XML_RNGP_UNKNOWN_ATTRIBUTE,
    XML_RNGP_UNKNOWN_COMBINE, XML_RNGP_UNKNOWN_CONSTRUCT, XML_RNGP_UNKNOWN_TYPE_LIB,
    XML_RNGP_URI_FRAGMENT, XML_RNGP_URI_NOT_ABSOLUTE, XML_RNGP_VALUE_EMPTY,
    XML_RNGP_VALUE_NO_CONTENT, XML_RNGP_XMLNS_NAME, XML_RNGP_XML_NS, XML_SAVE_CHAR_INVALID,
    XML_SAVE_NOT_UTF8, XML_SAVE_NO_DOCTYPE, XML_SAVE_UNKNOWN_ENCODING,
    XML_SCHEMAP_AG_PROPS_CORRECT, XML_SCHEMAP_ATTRFORMDEFAULT_VALUE,
    XML_SCHEMAP_ATTRGRP_NONAME_NOREF, XML_SCHEMAP_ATTR_NONAME_NOREF, XML_SCHEMAP_AU_PROPS_CORRECT,
    XML_SCHEMAP_AU_PROPS_CORRECT_2, XML_SCHEMAP_A_PROPS_CORRECT_2, XML_SCHEMAP_A_PROPS_CORRECT_3,
    XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF, XML_SCHEMAP_COS_ALL_LIMITED,
    XML_SCHEMAP_COS_CT_EXTENDS_1_1, XML_SCHEMAP_COS_CT_EXTENDS_1_2, XML_SCHEMAP_COS_CT_EXTENDS_1_3,
    XML_SCHEMAP_COS_ST_DERIVED_OK_2_1, XML_SCHEMAP_COS_ST_DERIVED_OK_2_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_1_1, XML_SCHEMAP_COS_ST_RESTRICTS_1_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1, XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_1, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_1, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5,
    XML_SCHEMAP_COS_VALID_DEFAULT_1, XML_SCHEMAP_COS_VALID_DEFAULT_2_1,
    XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1, XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2,
    XML_SCHEMAP_CT_PROPS_CORRECT_1, XML_SCHEMAP_CT_PROPS_CORRECT_2, XML_SCHEMAP_CT_PROPS_CORRECT_3,
    XML_SCHEMAP_CT_PROPS_CORRECT_4, XML_SCHEMAP_CT_PROPS_CORRECT_5, XML_SCHEMAP_CVC_SIMPLE_TYPE,
    XML_SCHEMAP_C_PROPS_CORRECT, XML_SCHEMAP_DEF_AND_PREFIX,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3, XML_SCHEMAP_ELEMFORMDEFAULT_VALUE,
    XML_SCHEMAP_ELEM_DEFAULT_FIXED, XML_SCHEMAP_ELEM_NONAME_NOREF, XML_SCHEMAP_EXTENSION_NO_BASE,
    XML_SCHEMAP_E_PROPS_CORRECT_2, XML_SCHEMAP_E_PROPS_CORRECT_3, XML_SCHEMAP_E_PROPS_CORRECT_4,
    XML_SCHEMAP_E_PROPS_CORRECT_5, XML_SCHEMAP_E_PROPS_CORRECT_6, XML_SCHEMAP_FACET_NO_VALUE,
    XML_SCHEMAP_FAILED_BUILD_IMPORT, XML_SCHEMAP_FAILED_LOAD, XML_SCHEMAP_FAILED_PARSE,
    XML_SCHEMAP_GROUP_NONAME_NOREF, XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI,
    XML_SCHEMAP_IMPORT_REDEFINE_NSNAME, XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI,
    XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI, XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI, XML_SCHEMAP_INTERNAL,
    XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE, XML_SCHEMAP_INVALID_ATTR_COMBINATION,
    XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION, XML_SCHEMAP_INVALID_ATTR_NAME,
    XML_SCHEMAP_INVALID_ATTR_USE, XML_SCHEMAP_INVALID_BOOLEAN, XML_SCHEMAP_INVALID_ENUM,
    XML_SCHEMAP_INVALID_FACET, XML_SCHEMAP_INVALID_FACET_VALUE, XML_SCHEMAP_INVALID_MAXOCCURS,
    XML_SCHEMAP_INVALID_MINOCCURS, XML_SCHEMAP_INVALID_REF_AND_SUBTYPE,
    XML_SCHEMAP_INVALID_WHITE_SPACE, XML_SCHEMAP_MG_PROPS_CORRECT_1,
    XML_SCHEMAP_MG_PROPS_CORRECT_2, XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD, XML_SCHEMAP_NOATTR_NOREF,
    XML_SCHEMAP_NOROOT, XML_SCHEMAP_NOTATION_NO_NAME, XML_SCHEMAP_NOTHING_TO_PARSE,
    XML_SCHEMAP_NOTYPE_NOREF, XML_SCHEMAP_NOT_DETERMINISTIC, XML_SCHEMAP_NOT_SCHEMA,
    XML_SCHEMAP_NO_XMLNS, XML_SCHEMAP_NO_XSI, XML_SCHEMAP_PREFIX_UNDEFINED,
    XML_SCHEMAP_P_PROPS_CORRECT_1, XML_SCHEMAP_P_PROPS_CORRECT_2_1,
    XML_SCHEMAP_P_PROPS_CORRECT_2_2, XML_SCHEMAP_RECURSIVE, XML_SCHEMAP_REDEFINED_ATTR,
    XML_SCHEMAP_REDEFINED_ATTRGROUP, XML_SCHEMAP_REDEFINED_ELEMENT, XML_SCHEMAP_REDEFINED_GROUP,
    XML_SCHEMAP_REDEFINED_NOTATION, XML_SCHEMAP_REDEFINED_TYPE, XML_SCHEMAP_REF_AND_CONTENT,
    XML_SCHEMAP_REF_AND_SUBTYPE, XML_SCHEMAP_REGEXP_INVALID, XML_SCHEMAP_RESTRICTION_NONAME_NOREF,
    XML_SCHEMAP_S4S_ATTR_INVALID_VALUE, XML_SCHEMAP_S4S_ATTR_MISSING,
    XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED, XML_SCHEMAP_S4S_ELEM_MISSING,
    XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED, XML_SCHEMAP_SIMPLETYPE_NONAME, XML_SCHEMAP_SRC_ATTRIBUTE_1,
    XML_SCHEMAP_SRC_ATTRIBUTE_2, XML_SCHEMAP_SRC_ATTRIBUTE_3_1, XML_SCHEMAP_SRC_ATTRIBUTE_3_2,
    XML_SCHEMAP_SRC_ATTRIBUTE_4, XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1,
    XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2, XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3, XML_SCHEMAP_SRC_CT_1,
    XML_SCHEMAP_SRC_ELEMENT_1, XML_SCHEMAP_SRC_ELEMENT_2_1, XML_SCHEMAP_SRC_ELEMENT_2_2,
    XML_SCHEMAP_SRC_ELEMENT_3, XML_SCHEMAP_SRC_IMPORT, XML_SCHEMAP_SRC_IMPORT_1_1,
    XML_SCHEMAP_SRC_IMPORT_1_2, XML_SCHEMAP_SRC_IMPORT_2, XML_SCHEMAP_SRC_IMPORT_2_1,
    XML_SCHEMAP_SRC_IMPORT_2_2, XML_SCHEMAP_SRC_IMPORT_3_1, XML_SCHEMAP_SRC_IMPORT_3_2,
    XML_SCHEMAP_SRC_INCLUDE, XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE, XML_SCHEMAP_SRC_REDEFINE,
    XML_SCHEMAP_SRC_RESOLVE, XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE,
    XML_SCHEMAP_SRC_SIMPLE_TYPE_1, XML_SCHEMAP_SRC_SIMPLE_TYPE_2, XML_SCHEMAP_SRC_SIMPLE_TYPE_3,
    XML_SCHEMAP_SRC_SIMPLE_TYPE_4, XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES,
    XML_SCHEMAP_ST_PROPS_CORRECT_1, XML_SCHEMAP_ST_PROPS_CORRECT_2, XML_SCHEMAP_ST_PROPS_CORRECT_3,
    XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE, XML_SCHEMAP_TYPE_AND_SUBTYPE,
    XML_SCHEMAP_UNION_NOT_EXPRESSIBLE, XML_SCHEMAP_UNKNOWN_ALL_CHILD,
    XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD, XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD,
    XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP, XML_SCHEMAP_UNKNOWN_ATTR_CHILD,
    XML_SCHEMAP_UNKNOWN_BASE_TYPE, XML_SCHEMAP_UNKNOWN_CHOICE_CHILD,
    XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD, XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD,
    XML_SCHEMAP_UNKNOWN_ELEM_CHILD, XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD,
    XML_SCHEMAP_UNKNOWN_FACET_CHILD, XML_SCHEMAP_UNKNOWN_FACET_TYPE,
    XML_SCHEMAP_UNKNOWN_GROUP_CHILD, XML_SCHEMAP_UNKNOWN_IMPORT_CHILD,
    XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD, XML_SCHEMAP_UNKNOWN_LIST_CHILD,
    XML_SCHEMAP_UNKNOWN_MEMBER_TYPE, XML_SCHEMAP_UNKNOWN_NOTATION_CHILD,
    XML_SCHEMAP_UNKNOWN_PREFIX, XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD, XML_SCHEMAP_UNKNOWN_REF,
    XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD, XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD,
    XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD, XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD,
    XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD, XML_SCHEMAP_UNKNOWN_TYPE,
    XML_SCHEMAP_UNKNOWN_UNION_CHILD, XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH,
    XML_SCHEMAP_WARN_ATTR_REDECL_PROH, XML_SCHEMAP_WARN_SKIP_SCHEMA,
    XML_SCHEMAP_WARN_UNLOCATED_SCHEMA, XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER,
    XML_SCHEMATRONV_ASSERT, XML_SCHEMATRONV_REPORT, XML_SCHEMAV_ATTRINVALID,
    XML_SCHEMAV_ATTRUNKNOWN, XML_SCHEMAV_CONSTRUCT, XML_SCHEMAV_CVC_ATTRIBUTE_1,
    XML_SCHEMAV_CVC_ATTRIBUTE_2, XML_SCHEMAV_CVC_ATTRIBUTE_3, XML_SCHEMAV_CVC_ATTRIBUTE_4,
    XML_SCHEMAV_CVC_AU, XML_SCHEMAV_CVC_COMPLEX_TYPE_1, XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2, XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4, XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1, XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_4, XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2, XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1,
    XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2, XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3,
    XML_SCHEMAV_CVC_ELT_1, XML_SCHEMAV_CVC_ELT_2, XML_SCHEMAV_CVC_ELT_3_1,
    XML_SCHEMAV_CVC_ELT_3_2_1, XML_SCHEMAV_CVC_ELT_3_2_2, XML_SCHEMAV_CVC_ELT_4_1,
    XML_SCHEMAV_CVC_ELT_4_2, XML_SCHEMAV_CVC_ELT_4_3, XML_SCHEMAV_CVC_ELT_5_1_1,
    XML_SCHEMAV_CVC_ELT_5_1_2, XML_SCHEMAV_CVC_ELT_5_2_1, XML_SCHEMAV_CVC_ELT_5_2_2_1,
    XML_SCHEMAV_CVC_ELT_5_2_2_2_1, XML_SCHEMAV_CVC_ELT_5_2_2_2_2, XML_SCHEMAV_CVC_ELT_6,
    XML_SCHEMAV_CVC_ELT_7, XML_SCHEMAV_CVC_ENUMERATION_VALID, XML_SCHEMAV_CVC_FACET_VALID,
    XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID, XML_SCHEMAV_CVC_IDC, XML_SCHEMAV_CVC_LENGTH_VALID,
    XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID, XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID,
    XML_SCHEMAV_CVC_MAXLENGTH_VALID, XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID,
    XML_SCHEMAV_CVC_MININCLUSIVE_VALID, XML_SCHEMAV_CVC_MINLENGTH_VALID,
    XML_SCHEMAV_CVC_PATTERN_VALID, XML_SCHEMAV_CVC_TOTALDIGITS_VALID, XML_SCHEMAV_CVC_TYPE_1,
    XML_SCHEMAV_CVC_TYPE_2, XML_SCHEMAV_CVC_TYPE_3_1_1, XML_SCHEMAV_CVC_TYPE_3_1_2,
    XML_SCHEMAV_CVC_WILDCARD, XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING, XML_SCHEMAV_ELEMCONT,
    XML_SCHEMAV_ELEMENT_CONTENT, XML_SCHEMAV_EXTRACONTENT, XML_SCHEMAV_FACET,
    XML_SCHEMAV_HAVEDEFAULT, XML_SCHEMAV_INTERNAL, XML_SCHEMAV_INVALIDATTR,
    XML_SCHEMAV_INVALIDELEM, XML_SCHEMAV_ISABSTRACT, XML_SCHEMAV_MISC, XML_SCHEMAV_MISSING,
    XML_SCHEMAV_NOROLLBACK, XML_SCHEMAV_NOROOT, XML_SCHEMAV_NOTDETERMINIST, XML_SCHEMAV_NOTEMPTY,
    XML_SCHEMAV_NOTNILLABLE, XML_SCHEMAV_NOTSIMPLE, XML_SCHEMAV_NOTTOPLEVEL, XML_SCHEMAV_NOTYPE,
    XML_SCHEMAV_UNDECLAREDELEM, XML_SCHEMAV_VALUE, XML_SCHEMAV_WRONGELEM, XML_TREE_INVALID_DEC,
    XML_TREE_INVALID_HEX, XML_TREE_NOT_UTF8, XML_TREE_UNTERMINATED_ENTITY, XML_WAR_CATALOG_PI,
    XML_WAR_ENTITY_REDEFINED, XML_WAR_LANG_VALUE, XML_WAR_NS_COLUMN, XML_WAR_NS_URI,
    XML_WAR_NS_URI_RELATIVE, XML_WAR_SPACE_VALUE, XML_WAR_UNDECLARED_ENTITY,
    XML_WAR_UNKNOWN_VERSION, XML_XINCLUDE_BUILD_FAILED, XML_XINCLUDE_DEPRECATED_NS,
    XML_XINCLUDE_ENTITY_DEF_MISMATCH, XML_XINCLUDE_FALLBACKS_IN_INCLUDE,
    XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE, XML_XINCLUDE_FRAGMENT_ID, XML_XINCLUDE_HREF_URI,
    XML_XINCLUDE_INCLUDE_IN_INCLUDE, XML_XINCLUDE_INVALID_CHAR, XML_XINCLUDE_MULTIPLE_ROOT,
    XML_XINCLUDE_NO_FALLBACK, XML_XINCLUDE_NO_HREF, XML_XINCLUDE_PARSE_VALUE,
    XML_XINCLUDE_RECURSION, XML_XINCLUDE_TEXT_DOCUMENT, XML_XINCLUDE_TEXT_FRAGMENT,
    XML_XINCLUDE_UNKNOWN_ENCODING, XML_XINCLUDE_XPTR_FAILED, XML_XINCLUDE_XPTR_RESULT,
    XML_XPATH_ENCODING_ERROR, XML_XPATH_EXPRESSION_OK, XML_XPATH_EXPR_ERROR,
    XML_XPATH_INVALID_ARITY, XML_XPATH_INVALID_CHAR_ERROR, XML_XPATH_INVALID_CTXT_POSITION,
    XML_XPATH_INVALID_CTXT_SIZE, XML_XPATH_INVALID_OPERAND, XML_XPATH_INVALID_PREDICATE_ERROR,
    XML_XPATH_INVALID_TYPE, XML_XPATH_MEMORY_ERROR, XML_XPATH_NUMBER_ERROR,
    XML_XPATH_START_LITERAL_ERROR, XML_XPATH_UNCLOSED_ERROR, XML_XPATH_UNDEF_PREFIX_ERROR,
    XML_XPATH_UNDEF_VARIABLE_ERROR, XML_XPATH_UNFINISHED_LITERAL_ERROR,
    XML_XPATH_UNKNOWN_FUNC_ERROR, XML_XPATH_VARIABLE_REF_ERROR, XML_XPTR_CHILDSEQ_START,
    XML_XPTR_EVAL_FAILED, XML_XPTR_EXTRA_OBJECTS, XML_XPTR_RESOURCE_ERROR,
    XML_XPTR_SUB_RESOURCE_ERROR, XML_XPTR_SYNTAX_ERROR, XML_XPTR_UNKNOWN_SCHEME,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcat, xmlStrchr, xmlStrcmp, xmlStrdup, xmlStrlen, xmlStrndup,
    xmlStrstr,
};
pub use self::FILE_h::FILE;
#[c2rust::src_loc = "35:1"]
unsafe extern "C" fn xmlURIErrMemory(mut extra: *const std::ffi::c_char) {
    if !extra.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_URI as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            extra,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
            extra,
        );
    } else {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_URI as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "207:1"]
unsafe extern "C" fn xmlParse3986Scheme(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = *str;
    if !(*cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32)
    {
        return 2 as std::ffi::c_int;
    }
    cur = cur.offset(1);
    cur;
    while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '+' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
    {
        cur = cur.offset(1);
        cur;
    }
    if !uri.is_null() {
        if !((*uri).scheme).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).scheme as *mut std::ffi::c_void);
        }
        (*uri).scheme = xmlStrndup(
            *str as *const xmlChar,
            cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
        ) as *mut std::ffi::c_char;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "243:1"]
unsafe extern "C" fn xmlParse3986Fragment(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = *str;
    while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '@' as i32
        || *cur as std::ffi::c_int == '/' as i32
        || *cur as std::ffi::c_int == '?' as i32
        || *cur as std::ffi::c_int == '[' as i32
        || *cur as std::ffi::c_int == ']' as i32
        || !uri.is_null()
            && (*uri).cleanup & 1 as std::ffi::c_int != 0
            && (*cur as std::ffi::c_int == '{' as i32
                || *cur as std::ffi::c_int == '}' as i32
                || *cur as std::ffi::c_int == '|' as i32
                || *cur as std::ffi::c_int == '\\' as i32
                || *cur as std::ffi::c_int == '^' as i32
                || *cur as std::ffi::c_int == '[' as i32
                || *cur as std::ffi::c_int == ']' as i32
                || *cur as std::ffi::c_int == '`' as i32)
    {
        if *cur as std::ffi::c_int == '%' as i32 {
            cur = cur.offset(3 as std::ffi::c_int as isize);
        } else {
            cur = cur.offset(1);
            cur;
        };
    }
    if !uri.is_null() {
        if !((*uri).fragment).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).fragment as *mut std::ffi::c_void);
        }
        if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
            (*uri).fragment = xmlStrndup(
                *str as *const xmlChar,
                cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
            ) as *mut std::ffi::c_char;
        } else {
            (*uri).fragment = xmlURIUnescapeString(
                *str,
                cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                0 as *mut std::ffi::c_char,
            );
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "280:1"]
unsafe extern "C" fn xmlParse3986Query(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = *str;
    while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '@' as i32
        || *cur as std::ffi::c_int == '/' as i32
        || *cur as std::ffi::c_int == '?' as i32
        || !uri.is_null()
            && (*uri).cleanup & 1 as std::ffi::c_int != 0
            && (*cur as std::ffi::c_int == '{' as i32
                || *cur as std::ffi::c_int == '}' as i32
                || *cur as std::ffi::c_int == '|' as i32
                || *cur as std::ffi::c_int == '\\' as i32
                || *cur as std::ffi::c_int == '^' as i32
                || *cur as std::ffi::c_int == '[' as i32
                || *cur as std::ffi::c_int == ']' as i32
                || *cur as std::ffi::c_int == '`' as i32)
    {
        if *cur as std::ffi::c_int == '%' as i32 {
            cur = cur.offset(3 as std::ffi::c_int as isize);
        } else {
            cur = cur.offset(1);
            cur;
        };
    }
    if !uri.is_null() {
        if !((*uri).query).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).query as *mut std::ffi::c_void);
        }
        if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
            (*uri).query = xmlStrndup(
                *str as *const xmlChar,
                cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
            ) as *mut std::ffi::c_char;
        } else {
            (*uri).query = xmlURIUnescapeString(
                *str,
                cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                0 as *mut std::ffi::c_char,
            );
        }
        if !((*uri).query_raw).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).query_raw as *mut std::ffi::c_void);
        }
        (*uri).query_raw = xmlStrndup(
            *str as *const xmlChar,
            cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
        ) as *mut std::ffi::c_char;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "324:1"]
unsafe extern "C" fn xmlParse3986Port(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = *str;
    let mut port: std::ffi::c_int = 0 as std::ffi::c_int;
    if *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            port = port * 10 as std::ffi::c_int + (*cur as std::ffi::c_int - '0' as i32);
            if port > 99999999 as std::ffi::c_int {
                port = 99999999 as std::ffi::c_int;
            }
            cur = cur.offset(1);
            cur;
        }
        if !uri.is_null() {
            (*uri).port = port;
        }
        *str = cur;
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "358:1"]
unsafe extern "C" fn xmlParse3986Userinfo(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    cur = *str;
    while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
    {
        if *cur as std::ffi::c_int == '%' as i32 {
            cur = cur.offset(3 as std::ffi::c_int as isize);
        } else {
            cur = cur.offset(1);
            cur;
        };
    }
    if *cur as std::ffi::c_int == '@' as i32 {
        if !uri.is_null() {
            if !((*uri).user).is_null() {
                xmlFree.expect("non-null function pointer")((*uri).user as *mut std::ffi::c_void);
            }
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).user = xmlStrndup(
                    *str as *const xmlChar,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).user = xmlURIUnescapeString(
                    *str,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        }
        *str = cur;
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "395:1"]
unsafe extern "C" fn xmlParse3986DecOctet(
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = *str;
    if !(*cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32) {
        return 1 as std::ffi::c_int;
    }
    if !(*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
    {
        cur = cur.offset(1);
        cur;
    } else if *cur as std::ffi::c_int != '0' as i32
        && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
        && !(*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
            && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
    {
        cur = cur.offset(2 as std::ffi::c_int as isize);
    } else if *cur as std::ffi::c_int == '1' as i32
        && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
        && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
            && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
    {
        cur = cur.offset(3 as std::ffi::c_int as isize);
    } else if *cur as std::ffi::c_int == '2' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '4' as i32
        && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
            && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
    {
        cur = cur.offset(3 as std::ffi::c_int as isize);
    } else if *cur as std::ffi::c_int == '2' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '5' as i32
        && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '5' as i32
    {
        cur = cur.offset(3 as std::ffi::c_int as isize);
    } else {
        return 1 as std::ffi::c_int;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "433:1"]
unsafe extern "C" fn xmlParse3986Host(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut cur: *const std::ffi::c_char = *str;
    let mut host: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    host = cur;
    if *cur as std::ffi::c_int == '[' as i32 {
        cur = cur.offset(1);
        cur;
        while *cur as std::ffi::c_int != ']' as i32
            && *cur as std::ffi::c_int != 0 as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int != ']' as i32 {
            return 1 as std::ffi::c_int;
        }
        cur = cur.offset(1);
        cur;
    } else {
        if *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            if xmlParse3986DecOctet(&mut cur) != 0 as std::ffi::c_int {
                current_block = 4998740838481351284;
            } else if *cur as std::ffi::c_int != '.' as i32 {
                current_block = 4998740838481351284;
            } else {
                cur = cur.offset(1);
                cur;
                if xmlParse3986DecOctet(&mut cur) != 0 as std::ffi::c_int {
                    current_block = 4998740838481351284;
                } else if *cur as std::ffi::c_int != '.' as i32 {
                    current_block = 4998740838481351284;
                } else if xmlParse3986DecOctet(&mut cur) != 0 as std::ffi::c_int {
                    current_block = 4998740838481351284;
                } else if *cur as std::ffi::c_int != '.' as i32 {
                    current_block = 4998740838481351284;
                } else if xmlParse3986DecOctet(&mut cur) != 0 as std::ffi::c_int {
                    current_block = 4998740838481351284;
                } else {
                    current_block = 18317553280858217567;
                }
            }
            match current_block {
                18317553280858217567 => {}
                _ => {
                    cur = *str;
                    current_block = 15652330335145281839;
                }
            }
        } else {
            current_block = 15652330335145281839;
        }
        match current_block {
            18317553280858217567 => {}
            _ => {
                while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
                    || *cur as std::ffi::c_int >= 'A' as i32
                        && *cur as std::ffi::c_int <= 'Z' as i32
                    || *cur as std::ffi::c_int >= '0' as i32
                        && *cur as std::ffi::c_int <= '9' as i32
                    || *cur as std::ffi::c_int == '-' as i32
                    || *cur as std::ffi::c_int == '.' as i32
                    || *cur as std::ffi::c_int == '_' as i32
                    || *cur as std::ffi::c_int == '~' as i32
                    || *cur as std::ffi::c_int == '%' as i32
                        && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= '0' as i32
                            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= '9' as i32
                            || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                >= 'a' as i32
                                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                    <= 'f' as i32
                            || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                >= 'A' as i32
                                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                    <= 'F' as i32)
                        && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= '0' as i32
                            && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= '9' as i32
                            || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                >= 'a' as i32
                                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                    <= 'f' as i32
                            || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                >= 'A' as i32
                                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                    <= 'F' as i32)
                    || (*cur as std::ffi::c_int == '!' as i32
                        || *cur as std::ffi::c_int == '$' as i32
                        || *cur as std::ffi::c_int == '&' as i32
                        || *cur as std::ffi::c_int == '(' as i32
                        || *cur as std::ffi::c_int == ')' as i32
                        || *cur as std::ffi::c_int == '*' as i32
                        || *cur as std::ffi::c_int == '+' as i32
                        || *cur as std::ffi::c_int == ',' as i32
                        || *cur as std::ffi::c_int == ';' as i32
                        || *cur as std::ffi::c_int == '=' as i32
                        || *cur as std::ffi::c_int == '\'' as i32)
                {
                    if *cur as std::ffi::c_int == '%' as i32 {
                        cur = cur.offset(3 as std::ffi::c_int as isize);
                    } else {
                        cur = cur.offset(1);
                        cur;
                    };
                }
            }
        }
    }
    if !uri.is_null() {
        if !((*uri).authority).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).authority as *mut std::ffi::c_void);
        }
        (*uri).authority = 0 as *mut std::ffi::c_char;
        if !((*uri).server).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).server as *mut std::ffi::c_void);
        }
        if cur != host {
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).server = xmlStrndup(
                    host as *const xmlChar,
                    cur.offset_from(host) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).server = xmlURIUnescapeString(
                    host,
                    cur.offset_from(host) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        } else {
            (*uri).server = 0 as *mut std::ffi::c_char;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "509:1"]
unsafe extern "C" fn xmlParse3986Authority(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    ret = xmlParse3986Userinfo(uri, &mut cur);
    if ret != 0 as std::ffi::c_int || *cur as std::ffi::c_int != '@' as i32 {
        cur = *str;
    } else {
        cur = cur.offset(1);
        cur;
    }
    ret = xmlParse3986Host(uri, &mut cur);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if *cur as std::ffi::c_int == ':' as i32 {
        cur = cur.offset(1);
        cur;
        ret = xmlParse3986Port(uri, &mut cur);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "551:1"]
unsafe extern "C" fn xmlParse3986Segment(
    mut str: *mut *const std::ffi::c_char,
    mut forbid: std::ffi::c_char,
    mut empty: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    cur = *str;
    if !(*cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '@' as i32)
    {
        if empty != 0 {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    while (*cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '@' as i32)
        && *cur as std::ffi::c_int != forbid as std::ffi::c_int
    {
        if *cur as std::ffi::c_int == '%' as i32 {
            cur = cur.offset(3 as std::ffi::c_int as isize);
        } else {
            cur = cur.offset(1);
            cur;
        };
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "580:1"]
unsafe extern "C" fn xmlParse3986PathAbEmpty(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    while *cur as std::ffi::c_int == '/' as i32 {
        cur = cur.offset(1);
        cur;
        ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 1 as std::ffi::c_int);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        if *str != cur {
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).path = xmlStrndup(
                    *str as *const xmlChar,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).path = xmlURIUnescapeString(
                    *str,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        } else {
            (*uri).path = 0 as *mut std::ffi::c_char;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "620:1"]
unsafe extern "C" fn xmlParse3986PathAbsolute(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    if *cur as std::ffi::c_int != '/' as i32 {
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(1);
    cur;
    ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 0 as std::ffi::c_int);
    if ret == 0 as std::ffi::c_int {
        while *cur as std::ffi::c_int == '/' as i32 {
            cur = cur.offset(1);
            cur;
            ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 1 as std::ffi::c_int);
            if ret != 0 as std::ffi::c_int {
                return ret;
            }
        }
    }
    if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        if cur != *str {
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).path = xmlStrndup(
                    *str as *const xmlChar,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).path = xmlURIUnescapeString(
                    *str,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        } else {
            (*uri).path = 0 as *mut std::ffi::c_char;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "666:1"]
unsafe extern "C" fn xmlParse3986PathRootless(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 0 as std::ffi::c_int);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    while *cur as std::ffi::c_int == '/' as i32 {
        cur = cur.offset(1);
        cur;
        ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 1 as std::ffi::c_int);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        if cur != *str {
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).path = xmlStrndup(
                    *str as *const xmlChar,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).path = xmlURIUnescapeString(
                    *str,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        } else {
            (*uri).path = 0 as *mut std::ffi::c_char;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "708:1"]
unsafe extern "C" fn xmlParse3986PathNoScheme(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    ret = xmlParse3986Segment(
        &mut cur,
        ':' as i32 as std::ffi::c_char,
        0 as std::ffi::c_int,
    );
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    while *cur as std::ffi::c_int == '/' as i32 {
        cur = cur.offset(1);
        cur;
        ret = xmlParse3986Segment(&mut cur, 0 as std::ffi::c_char, 1 as std::ffi::c_int);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        if cur != *str {
            if (*uri).cleanup & 2 as std::ffi::c_int != 0 {
                (*uri).path = xmlStrndup(
                    *str as *const xmlChar,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                ) as *mut std::ffi::c_char;
            } else {
                (*uri).path = xmlURIUnescapeString(
                    *str,
                    cur.offset_from(*str) as std::ffi::c_long as std::ffi::c_int,
                    0 as *mut std::ffi::c_char,
                );
            }
        } else {
            (*uri).path = 0 as *mut std::ffi::c_char;
        }
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "753:1"]
unsafe extern "C" fn xmlParse3986HierPart(
    mut uri: xmlURIPtr,
    mut str: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0;
    cur = *str;
    if *cur as std::ffi::c_int == '/' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
    {
        cur = cur.offset(2 as std::ffi::c_int as isize);
        ret = xmlParse3986Authority(uri, &mut cur);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
        if ((*uri).server).is_null() {
            (*uri).port = -(1 as std::ffi::c_int);
        }
        ret = xmlParse3986PathAbEmpty(uri, &mut cur);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
        *str = cur;
        return 0 as std::ffi::c_int;
    } else if *cur as std::ffi::c_int == '/' as i32 {
        ret = xmlParse3986PathAbsolute(uri, &mut cur);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    } else if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '~' as i32
        || *cur as std::ffi::c_int == '%' as i32
            && (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*cur as std::ffi::c_int == '!' as i32
            || *cur as std::ffi::c_int == '$' as i32
            || *cur as std::ffi::c_int == '&' as i32
            || *cur as std::ffi::c_int == '(' as i32
            || *cur as std::ffi::c_int == ')' as i32
            || *cur as std::ffi::c_int == '*' as i32
            || *cur as std::ffi::c_int == '+' as i32
            || *cur as std::ffi::c_int == ',' as i32
            || *cur as std::ffi::c_int == ';' as i32
            || *cur as std::ffi::c_int == '=' as i32
            || *cur as std::ffi::c_int == '\'' as i32)
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '@' as i32
    {
        ret = xmlParse3986PathRootless(uri, &mut cur);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    } else if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        (*uri).path = 0 as *mut std::ffi::c_char;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "804:1"]
unsafe extern "C" fn xmlParse3986RelativeRef(
    mut uri: xmlURIPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if *str as std::ffi::c_int == '/' as i32
        && *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
    {
        str = str.offset(2 as std::ffi::c_int as isize);
        ret = xmlParse3986Authority(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
        ret = xmlParse3986PathAbEmpty(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    } else if *str as std::ffi::c_int == '/' as i32 {
        ret = xmlParse3986PathAbsolute(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    } else if *str as std::ffi::c_int >= 'a' as i32 && *str as std::ffi::c_int <= 'z' as i32
        || *str as std::ffi::c_int >= 'A' as i32 && *str as std::ffi::c_int <= 'Z' as i32
        || *str as std::ffi::c_int >= '0' as i32 && *str as std::ffi::c_int <= '9' as i32
        || *str as std::ffi::c_int == '-' as i32
        || *str as std::ffi::c_int == '.' as i32
        || *str as std::ffi::c_int == '_' as i32
        || *str as std::ffi::c_int == '~' as i32
        || *str as std::ffi::c_int == '%' as i32
            && (*str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
            && (*str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                || *str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'f' as i32
                || *str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *str.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= 'F' as i32)
        || (*str as std::ffi::c_int == '!' as i32
            || *str as std::ffi::c_int == '$' as i32
            || *str as std::ffi::c_int == '&' as i32
            || *str as std::ffi::c_int == '(' as i32
            || *str as std::ffi::c_int == ')' as i32
            || *str as std::ffi::c_int == '*' as i32
            || *str as std::ffi::c_int == '+' as i32
            || *str as std::ffi::c_int == ',' as i32
            || *str as std::ffi::c_int == ';' as i32
            || *str as std::ffi::c_int == '=' as i32
            || *str as std::ffi::c_int == '\'' as i32)
        || *str as std::ffi::c_int == ':' as i32
        || *str as std::ffi::c_int == '@' as i32
    {
        ret = xmlParse3986PathNoScheme(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    } else if !uri.is_null() {
        if !((*uri).path).is_null() {
            xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
        }
        (*uri).path = 0 as *mut std::ffi::c_char;
    }
    if *str as std::ffi::c_int == '?' as i32 {
        str = str.offset(1);
        str;
        ret = xmlParse3986Query(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if *str as std::ffi::c_int == '#' as i32 {
        str = str.offset(1);
        str;
        ret = xmlParse3986Fragment(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if *str as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlCleanURI(uri);
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "858:1"]
unsafe extern "C" fn xmlParse3986URI(
    mut uri: xmlURIPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = xmlParse3986Scheme(uri, &mut str);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if *str as std::ffi::c_int != ':' as i32 {
        return 1 as std::ffi::c_int;
    }
    str = str.offset(1);
    str;
    ret = xmlParse3986HierPart(uri, &mut str);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if *str as std::ffi::c_int == '?' as i32 {
        str = str.offset(1);
        str;
        ret = xmlParse3986Query(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if *str as std::ffi::c_int == '#' as i32 {
        str = str.offset(1);
        str;
        ret = xmlParse3986Fragment(uri, &mut str);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
    }
    if *str as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlCleanURI(uri);
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "899:1"]
unsafe extern "C" fn xmlParse3986URIReference(
    mut uri: xmlURIPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlCleanURI(uri);
    ret = xmlParse3986URI(uri, str);
    if ret != 0 as std::ffi::c_int {
        xmlCleanURI(uri);
        ret = xmlParse3986RelativeRef(uri, str);
        if ret != 0 as std::ffi::c_int {
            xmlCleanURI(uri);
            return ret;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "933:1"]
pub unsafe extern "C" fn xmlParseURI(mut str: *const std::ffi::c_char) -> xmlURIPtr {
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut ret: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as xmlURIPtr;
    }
    uri = xmlCreateURI();
    if !uri.is_null() {
        ret = xmlParse3986URIReference(uri, str);
        if ret != 0 {
            xmlFreeURI(uri);
            return 0 as xmlURIPtr;
        }
    }
    return uri;
}
#[no_mangle]
#[c2rust::src_loc = "963:1"]
pub unsafe extern "C" fn xmlParseURIReference(
    mut uri: xmlURIPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    return xmlParse3986URIReference(uri, str);
}
#[no_mangle]
#[c2rust::src_loc = "979:1"]
pub unsafe extern "C" fn xmlParseURIRaw(
    mut str: *const std::ffi::c_char,
    mut raw: std::ffi::c_int,
) -> xmlURIPtr {
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut ret: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as xmlURIPtr;
    }
    uri = xmlCreateURI();
    if !uri.is_null() {
        if raw != 0 {
            (*uri).cleanup |= 2 as std::ffi::c_int;
        }
        ret = xmlParseURIReference(uri, str);
        if ret != 0 {
            xmlFreeURI(uri);
            return 0 as xmlURIPtr;
        }
    }
    return uri;
}
#[no_mangle]
#[c2rust::src_loc = "1013:1"]
pub unsafe extern "C" fn xmlCreateURI() -> xmlURIPtr {
    let mut ret: xmlURIPtr = 0 as *mut xmlURI;
    ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlURI>() as size_t)
        as xmlURIPtr;
    if ret.is_null() {
        xmlURIErrMemory(b"creating URI structure\n\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlURIPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlURI>() as size_t,
    );
    return ret;
}
#[c2rust::src_loc = "1032:1"]
unsafe extern "C" fn xmlSaveUriRealloc(
    mut ret: *mut xmlChar,
    mut max: *mut std::ffi::c_int,
) -> *mut xmlChar {
    let mut temp: *mut xmlChar = 0 as *mut xmlChar;
    let mut tmp: std::ffi::c_int = 0;
    if *max > 1024 as std::ffi::c_int * 1024 as std::ffi::c_int {
        xmlURIErrMemory(
            b"reaching arbitrary MAX_URI_LENGTH limit\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    tmp = *max * 2 as std::ffi::c_int;
    temp = xmlRealloc.expect("non-null function pointer")(
        ret as *mut std::ffi::c_void,
        (tmp + 1 as std::ffi::c_int) as size_t,
    ) as *mut xmlChar;
    if temp.is_null() {
        xmlURIErrMemory(b"saving URI\n\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    *max = tmp;
    return temp;
}
#[no_mangle]
#[c2rust::src_loc = "1059:1"]
pub unsafe extern "C" fn xmlSaveUri(mut uri: xmlURIPtr) -> *mut xmlChar {
    let mut current_block: u64;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut temp: *mut xmlChar = 0 as *mut xmlChar;
    let mut p: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut len: std::ffi::c_int = 0;
    let mut max: std::ffi::c_int = 0;
    if uri.is_null() {
        return 0 as *mut xmlChar;
    }
    max = 80 as std::ffi::c_int;
    ret = xmlMallocAtomic.expect("non-null function pointer")(
        ((max + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlURIErrMemory(b"saving URI\n\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    len = 0 as std::ffi::c_int;
    if !((*uri).scheme).is_null() {
        p = (*uri).scheme;
        loop {
            if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                current_block = 10048703153582371463;
                break;
            }
            if len >= max {
                temp = xmlSaveUriRealloc(ret, &mut max);
                if temp.is_null() {
                    current_block = 18213573304738248343;
                    break;
                }
                ret = temp;
            }
            let fresh0 = p;
            p = p.offset(1);
            let fresh1 = len;
            len = len + 1;
            *ret.offset(fresh1 as isize) = *fresh0 as xmlChar;
        }
        match current_block {
            18213573304738248343 => {}
            _ => {
                if len >= max {
                    temp = xmlSaveUriRealloc(ret, &mut max);
                    if temp.is_null() {
                        current_block = 18213573304738248343;
                    } else {
                        ret = temp;
                        current_block = 5689001924483802034;
                    }
                } else {
                    current_block = 5689001924483802034;
                }
                match current_block {
                    18213573304738248343 => {}
                    _ => {
                        let fresh2 = len;
                        len = len + 1;
                        *ret.offset(fresh2 as isize) = ':' as i32 as xmlChar;
                        current_block = 12124785117276362961;
                    }
                }
            }
        }
    } else {
        current_block = 12124785117276362961;
    }
    match current_block {
        12124785117276362961 => {
            if !((*uri).opaque).is_null() {
                p = (*uri).opaque;
                loop {
                    if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                        current_block = 15321816652064063775;
                        break;
                    }
                    if len + 3 as std::ffi::c_int >= max {
                        temp = xmlSaveUriRealloc(ret, &mut max);
                        if temp.is_null() {
                            current_block = 18213573304738248343;
                            break;
                        }
                        ret = temp;
                    }
                    if *p as std::ffi::c_int == ';' as i32
                        || *p as std::ffi::c_int == '/' as i32
                        || *p as std::ffi::c_int == '?' as i32
                        || *p as std::ffi::c_int == ':' as i32
                        || *p as std::ffi::c_int == '@' as i32
                        || *p as std::ffi::c_int == '&' as i32
                        || *p as std::ffi::c_int == '=' as i32
                        || *p as std::ffi::c_int == '+' as i32
                        || *p as std::ffi::c_int == '$' as i32
                        || *p as std::ffi::c_int == ',' as i32
                        || *p as std::ffi::c_int == '[' as i32
                        || *p as std::ffi::c_int == ']' as i32
                        || (*p as std::ffi::c_int >= 'a' as i32
                            && *p as std::ffi::c_int <= 'z' as i32
                            || *p as std::ffi::c_int >= 'A' as i32
                                && *p as std::ffi::c_int <= 'Z' as i32
                            || *p as std::ffi::c_int >= '0' as i32
                                && *p as std::ffi::c_int <= '9' as i32
                            || (*p as std::ffi::c_int == '-' as i32
                                || *p as std::ffi::c_int == '_' as i32
                                || *p as std::ffi::c_int == '.' as i32
                                || *p as std::ffi::c_int == '!' as i32
                                || *p as std::ffi::c_int == '~' as i32
                                || *p as std::ffi::c_int == '*' as i32
                                || *p as std::ffi::c_int == '\'' as i32
                                || *p as std::ffi::c_int == '(' as i32
                                || *p as std::ffi::c_int == ')' as i32))
                    {
                        let fresh3 = p;
                        p = p.offset(1);
                        let fresh4 = len;
                        len = len + 1;
                        *ret.offset(fresh4 as isize) = *fresh3 as xmlChar;
                    } else {
                        let fresh5 = p;
                        p = p.offset(1);
                        let mut val: std::ffi::c_int =
                            *(fresh5 as *mut std::ffi::c_uchar) as std::ffi::c_int;
                        let mut hi: std::ffi::c_int = val / 0x10 as std::ffi::c_int;
                        let mut lo: std::ffi::c_int = val % 0x10 as std::ffi::c_int;
                        let fresh6 = len;
                        len = len + 1;
                        *ret.offset(fresh6 as isize) = '%' as i32 as xmlChar;
                        let fresh7 = len;
                        len = len + 1;
                        *ret.offset(fresh7 as isize) = (hi
                            + (if hi > 9 as std::ffi::c_int {
                                'A' as i32 - 10 as std::ffi::c_int
                            } else {
                                '0' as i32
                            })) as xmlChar;
                        let fresh8 = len;
                        len = len + 1;
                        *ret.offset(fresh8 as isize) = (lo
                            + (if lo > 9 as std::ffi::c_int {
                                'A' as i32 - 10 as std::ffi::c_int
                            } else {
                                '0' as i32
                            })) as xmlChar;
                    }
                }
            } else {
                if !((*uri).server).is_null() || (*uri).port == -(1 as std::ffi::c_int) {
                    if len + 3 as std::ffi::c_int >= max {
                        temp = xmlSaveUriRealloc(ret, &mut max);
                        if temp.is_null() {
                            current_block = 18213573304738248343;
                        } else {
                            ret = temp;
                            current_block = 1836292691772056875;
                        }
                    } else {
                        current_block = 1836292691772056875;
                    }
                    match current_block {
                        18213573304738248343 => {}
                        _ => {
                            let fresh9 = len;
                            len = len + 1;
                            *ret.offset(fresh9 as isize) = '/' as i32 as xmlChar;
                            let fresh10 = len;
                            len = len + 1;
                            *ret.offset(fresh10 as isize) = '/' as i32 as xmlChar;
                            if !((*uri).user).is_null() {
                                p = (*uri).user;
                                loop {
                                    if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                                        current_block = 13460095289871124136;
                                        break;
                                    }
                                    if len + 3 as std::ffi::c_int >= max {
                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                        if temp.is_null() {
                                            current_block = 18213573304738248343;
                                            break;
                                        }
                                        ret = temp;
                                    }
                                    if *p as std::ffi::c_int >= 'a' as i32
                                        && *p as std::ffi::c_int <= 'z' as i32
                                        || *p as std::ffi::c_int >= 'A' as i32
                                            && *p as std::ffi::c_int <= 'Z' as i32
                                        || *p as std::ffi::c_int >= '0' as i32
                                            && *p as std::ffi::c_int <= '9' as i32
                                        || (*p as std::ffi::c_int == '-' as i32
                                            || *p as std::ffi::c_int == '_' as i32
                                            || *p as std::ffi::c_int == '.' as i32
                                            || *p as std::ffi::c_int == '!' as i32
                                            || *p as std::ffi::c_int == '~' as i32
                                            || *p as std::ffi::c_int == '*' as i32
                                            || *p as std::ffi::c_int == '\'' as i32
                                            || *p as std::ffi::c_int == '(' as i32
                                            || *p as std::ffi::c_int == ')' as i32)
                                        || *p as std::ffi::c_int == ';' as i32
                                        || *p as std::ffi::c_int == ':' as i32
                                        || *p as std::ffi::c_int == '&' as i32
                                        || *p as std::ffi::c_int == '=' as i32
                                        || *p as std::ffi::c_int == '+' as i32
                                        || *p as std::ffi::c_int == '$' as i32
                                        || *p as std::ffi::c_int == ',' as i32
                                    {
                                        let fresh11 = p;
                                        p = p.offset(1);
                                        let fresh12 = len;
                                        len = len + 1;
                                        *ret.offset(fresh12 as isize) = *fresh11 as xmlChar;
                                    } else {
                                        let fresh13 = p;
                                        p = p.offset(1);
                                        let mut val_0: std::ffi::c_int =
                                            *(fresh13 as *mut std::ffi::c_uchar) as std::ffi::c_int;
                                        let mut hi_0: std::ffi::c_int =
                                            val_0 / 0x10 as std::ffi::c_int;
                                        let mut lo_0: std::ffi::c_int =
                                            val_0 % 0x10 as std::ffi::c_int;
                                        let fresh14 = len;
                                        len = len + 1;
                                        *ret.offset(fresh14 as isize) = '%' as i32 as xmlChar;
                                        let fresh15 = len;
                                        len = len + 1;
                                        *ret.offset(fresh15 as isize) = (hi_0
                                            + (if hi_0 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                        let fresh16 = len;
                                        len = len + 1;
                                        *ret.offset(fresh16 as isize) = (lo_0
                                            + (if lo_0 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                    }
                                }
                                match current_block {
                                    18213573304738248343 => {}
                                    _ => {
                                        if len + 3 as std::ffi::c_int >= max {
                                            temp = xmlSaveUriRealloc(ret, &mut max);
                                            if temp.is_null() {
                                                current_block = 18213573304738248343;
                                            } else {
                                                ret = temp;
                                                current_block = 13321564401369230990;
                                            }
                                        } else {
                                            current_block = 13321564401369230990;
                                        }
                                        match current_block {
                                            18213573304738248343 => {}
                                            _ => {
                                                let fresh17 = len;
                                                len = len + 1;
                                                *ret.offset(fresh17 as isize) =
                                                    '@' as i32 as xmlChar;
                                                current_block = 7018308795614528254;
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 7018308795614528254;
                            }
                            match current_block {
                                18213573304738248343 => {}
                                _ => {
                                    if !((*uri).server).is_null() {
                                        p = (*uri).server;
                                        loop {
                                            if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                                                current_block = 3546145585875536353;
                                                break;
                                            }
                                            if len >= max {
                                                temp = xmlSaveUriRealloc(ret, &mut max);
                                                if temp.is_null() {
                                                    current_block = 18213573304738248343;
                                                    break;
                                                }
                                                ret = temp;
                                            }
                                            let fresh18 = p;
                                            p = p.offset(1);
                                            let fresh19 = len;
                                            len = len + 1;
                                            *ret.offset(fresh19 as isize) = *fresh18 as xmlChar;
                                        }
                                        match current_block {
                                            18213573304738248343 => {}
                                            _ => {
                                                if (*uri).port > 0 as std::ffi::c_int {
                                                    if len + 10 as std::ffi::c_int >= max {
                                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                                        if temp.is_null() {
                                                            current_block = 18213573304738248343;
                                                        } else {
                                                            ret = temp;
                                                            current_block = 317151059986244064;
                                                        }
                                                    } else {
                                                        current_block = 317151059986244064;
                                                    }
                                                    match current_block {
                                                        18213573304738248343 => {}
                                                        _ => {
                                                            len += snprintf(
                                                                &mut *ret.offset(len as isize)
                                                                    as *mut xmlChar
                                                                    as *mut std::ffi::c_char,
                                                                (max - len) as size_t,
                                                                b":%d\0" as *const u8
                                                                    as *const std::ffi::c_char,
                                                                (*uri).port,
                                                            );
                                                            current_block = 496303045384785551;
                                                        }
                                                    }
                                                } else {
                                                    current_block = 496303045384785551;
                                                }
                                            }
                                        }
                                    } else {
                                        current_block = 496303045384785551;
                                    }
                                }
                            }
                        }
                    }
                } else if !((*uri).authority).is_null() {
                    if len + 3 as std::ffi::c_int >= max {
                        temp = xmlSaveUriRealloc(ret, &mut max);
                        if temp.is_null() {
                            current_block = 18213573304738248343;
                        } else {
                            ret = temp;
                            current_block = 12961834331865314435;
                        }
                    } else {
                        current_block = 12961834331865314435;
                    }
                    match current_block {
                        18213573304738248343 => {}
                        _ => {
                            let fresh20 = len;
                            len = len + 1;
                            *ret.offset(fresh20 as isize) = '/' as i32 as xmlChar;
                            let fresh21 = len;
                            len = len + 1;
                            *ret.offset(fresh21 as isize) = '/' as i32 as xmlChar;
                            p = (*uri).authority;
                            loop {
                                if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                                    current_block = 496303045384785551;
                                    break;
                                }
                                if len + 3 as std::ffi::c_int >= max {
                                    temp = xmlSaveUriRealloc(ret, &mut max);
                                    if temp.is_null() {
                                        current_block = 18213573304738248343;
                                        break;
                                    }
                                    ret = temp;
                                }
                                if *p as std::ffi::c_int >= 'a' as i32
                                    && *p as std::ffi::c_int <= 'z' as i32
                                    || *p as std::ffi::c_int >= 'A' as i32
                                        && *p as std::ffi::c_int <= 'Z' as i32
                                    || *p as std::ffi::c_int >= '0' as i32
                                        && *p as std::ffi::c_int <= '9' as i32
                                    || (*p as std::ffi::c_int == '-' as i32
                                        || *p as std::ffi::c_int == '_' as i32
                                        || *p as std::ffi::c_int == '.' as i32
                                        || *p as std::ffi::c_int == '!' as i32
                                        || *p as std::ffi::c_int == '~' as i32
                                        || *p as std::ffi::c_int == '*' as i32
                                        || *p as std::ffi::c_int == '\'' as i32
                                        || *p as std::ffi::c_int == '(' as i32
                                        || *p as std::ffi::c_int == ')' as i32)
                                    || *p as std::ffi::c_int == '$' as i32
                                    || *p as std::ffi::c_int == ',' as i32
                                    || *p as std::ffi::c_int == ';' as i32
                                    || *p as std::ffi::c_int == ':' as i32
                                    || *p as std::ffi::c_int == '@' as i32
                                    || *p as std::ffi::c_int == '&' as i32
                                    || *p as std::ffi::c_int == '=' as i32
                                    || *p as std::ffi::c_int == '+' as i32
                                {
                                    let fresh22 = p;
                                    p = p.offset(1);
                                    let fresh23 = len;
                                    len = len + 1;
                                    *ret.offset(fresh23 as isize) = *fresh22 as xmlChar;
                                } else {
                                    let fresh24 = p;
                                    p = p.offset(1);
                                    let mut val_1: std::ffi::c_int =
                                        *(fresh24 as *mut std::ffi::c_uchar) as std::ffi::c_int;
                                    let mut hi_1: std::ffi::c_int = val_1 / 0x10 as std::ffi::c_int;
                                    let mut lo_1: std::ffi::c_int = val_1 % 0x10 as std::ffi::c_int;
                                    let fresh25 = len;
                                    len = len + 1;
                                    *ret.offset(fresh25 as isize) = '%' as i32 as xmlChar;
                                    let fresh26 = len;
                                    len = len + 1;
                                    *ret.offset(fresh26 as isize) = (hi_1
                                        + (if hi_1 > 9 as std::ffi::c_int {
                                            'A' as i32 - 10 as std::ffi::c_int
                                        } else {
                                            '0' as i32
                                        }))
                                        as xmlChar;
                                    let fresh27 = len;
                                    len = len + 1;
                                    *ret.offset(fresh27 as isize) = (lo_1
                                        + (if lo_1 > 9 as std::ffi::c_int {
                                            'A' as i32 - 10 as std::ffi::c_int
                                        } else {
                                            '0' as i32
                                        }))
                                        as xmlChar;
                                }
                            }
                        }
                    }
                } else if !((*uri).scheme).is_null() {
                    if len + 3 as std::ffi::c_int >= max {
                        temp = xmlSaveUriRealloc(ret, &mut max);
                        if temp.is_null() {
                            current_block = 18213573304738248343;
                        } else {
                            ret = temp;
                            current_block = 496303045384785551;
                        }
                    } else {
                        current_block = 496303045384785551;
                    }
                } else {
                    current_block = 496303045384785551;
                }
                match current_block {
                    18213573304738248343 => {}
                    _ => {
                        if !((*uri).path).is_null() {
                            p = (*uri).path;
                            if !((*uri).scheme).is_null()
                                && *p.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                                    == '/' as i32
                                && (*p.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                    >= 'a' as i32
                                    && *p.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                        <= 'z' as i32
                                    || *p.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                        >= 'A' as i32
                                        && *p.offset(1 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            <= 'Z' as i32)
                                && *p.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                    == ':' as i32
                                && xmlStrEqual(
                                    (*uri).scheme as *mut xmlChar,
                                    b"file\0" as *const u8 as *const std::ffi::c_char
                                        as *mut xmlChar,
                                ) != 0
                            {
                                if len + 3 as std::ffi::c_int >= max {
                                    temp = xmlSaveUriRealloc(ret, &mut max);
                                    if temp.is_null() {
                                        current_block = 18213573304738248343;
                                    } else {
                                        ret = temp;
                                        current_block = 7416055328783156979;
                                    }
                                } else {
                                    current_block = 7416055328783156979;
                                }
                                match current_block {
                                    18213573304738248343 => {}
                                    _ => {
                                        let fresh28 = p;
                                        p = p.offset(1);
                                        let fresh29 = len;
                                        len = len + 1;
                                        *ret.offset(fresh29 as isize) = *fresh28 as xmlChar;
                                        let fresh30 = p;
                                        p = p.offset(1);
                                        let fresh31 = len;
                                        len = len + 1;
                                        *ret.offset(fresh31 as isize) = *fresh30 as xmlChar;
                                        let fresh32 = p;
                                        p = p.offset(1);
                                        let fresh33 = len;
                                        len = len + 1;
                                        *ret.offset(fresh33 as isize) = *fresh32 as xmlChar;
                                        current_block = 13824533195664196414;
                                    }
                                }
                            } else {
                                current_block = 13824533195664196414;
                            }
                            match current_block {
                                18213573304738248343 => {}
                                _ => loop {
                                    if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                                        current_block = 16590946904645350046;
                                        break;
                                    }
                                    if len + 3 as std::ffi::c_int >= max {
                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                        if temp.is_null() {
                                            current_block = 18213573304738248343;
                                            break;
                                        }
                                        ret = temp;
                                    }
                                    if *p as std::ffi::c_int >= 'a' as i32
                                        && *p as std::ffi::c_int <= 'z' as i32
                                        || *p as std::ffi::c_int >= 'A' as i32
                                            && *p as std::ffi::c_int <= 'Z' as i32
                                        || *p as std::ffi::c_int >= '0' as i32
                                            && *p as std::ffi::c_int <= '9' as i32
                                        || (*p as std::ffi::c_int == '-' as i32
                                            || *p as std::ffi::c_int == '_' as i32
                                            || *p as std::ffi::c_int == '.' as i32
                                            || *p as std::ffi::c_int == '!' as i32
                                            || *p as std::ffi::c_int == '~' as i32
                                            || *p as std::ffi::c_int == '*' as i32
                                            || *p as std::ffi::c_int == '\'' as i32
                                            || *p as std::ffi::c_int == '(' as i32
                                            || *p as std::ffi::c_int == ')' as i32)
                                        || *p as std::ffi::c_int == '/' as i32
                                        || *p as std::ffi::c_int == ';' as i32
                                        || *p as std::ffi::c_int == '@' as i32
                                        || *p as std::ffi::c_int == '&' as i32
                                        || *p as std::ffi::c_int == '=' as i32
                                        || *p as std::ffi::c_int == '+' as i32
                                        || *p as std::ffi::c_int == '$' as i32
                                        || *p as std::ffi::c_int == ',' as i32
                                    {
                                        let fresh34 = p;
                                        p = p.offset(1);
                                        let fresh35 = len;
                                        len = len + 1;
                                        *ret.offset(fresh35 as isize) = *fresh34 as xmlChar;
                                    } else {
                                        let fresh36 = p;
                                        p = p.offset(1);
                                        let mut val_2: std::ffi::c_int =
                                            *(fresh36 as *mut std::ffi::c_uchar) as std::ffi::c_int;
                                        let mut hi_2: std::ffi::c_int =
                                            val_2 / 0x10 as std::ffi::c_int;
                                        let mut lo_2: std::ffi::c_int =
                                            val_2 % 0x10 as std::ffi::c_int;
                                        let fresh37 = len;
                                        len = len + 1;
                                        *ret.offset(fresh37 as isize) = '%' as i32 as xmlChar;
                                        let fresh38 = len;
                                        len = len + 1;
                                        *ret.offset(fresh38 as isize) = (hi_2
                                            + (if hi_2 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                        let fresh39 = len;
                                        len = len + 1;
                                        *ret.offset(fresh39 as isize) = (lo_2
                                            + (if lo_2 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                    }
                                },
                            }
                        } else {
                            current_block = 16590946904645350046;
                        }
                        match current_block {
                            18213573304738248343 => {}
                            _ => {
                                if !((*uri).query_raw).is_null() {
                                    if len + 1 as std::ffi::c_int >= max {
                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                        if temp.is_null() {
                                            current_block = 18213573304738248343;
                                        } else {
                                            ret = temp;
                                            current_block = 14953815020842398287;
                                        }
                                    } else {
                                        current_block = 14953815020842398287;
                                    }
                                    match current_block {
                                        18213573304738248343 => {}
                                        _ => {
                                            let fresh40 = len;
                                            len = len + 1;
                                            *ret.offset(fresh40 as isize) = '?' as i32 as xmlChar;
                                            p = (*uri).query_raw;
                                            loop {
                                                if !(*p as std::ffi::c_int != 0 as std::ffi::c_int)
                                                {
                                                    current_block = 15321816652064063775;
                                                    break;
                                                }
                                                if len + 1 as std::ffi::c_int >= max {
                                                    temp = xmlSaveUriRealloc(ret, &mut max);
                                                    if temp.is_null() {
                                                        current_block = 18213573304738248343;
                                                        break;
                                                    }
                                                    ret = temp;
                                                }
                                                let fresh41 = p;
                                                p = p.offset(1);
                                                let fresh42 = len;
                                                len = len + 1;
                                                *ret.offset(fresh42 as isize) = *fresh41 as xmlChar;
                                            }
                                        }
                                    }
                                } else if !((*uri).query).is_null() {
                                    if len + 3 as std::ffi::c_int >= max {
                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                        if temp.is_null() {
                                            current_block = 18213573304738248343;
                                        } else {
                                            ret = temp;
                                            current_block = 18039443766442739006;
                                        }
                                    } else {
                                        current_block = 18039443766442739006;
                                    }
                                    match current_block {
                                        18213573304738248343 => {}
                                        _ => {
                                            let fresh43 = len;
                                            len = len + 1;
                                            *ret.offset(fresh43 as isize) = '?' as i32 as xmlChar;
                                            p = (*uri).query;
                                            loop {
                                                if !(*p as std::ffi::c_int != 0 as std::ffi::c_int)
                                                {
                                                    current_block = 15321816652064063775;
                                                    break;
                                                }
                                                if len + 3 as std::ffi::c_int >= max {
                                                    temp = xmlSaveUriRealloc(ret, &mut max);
                                                    if temp.is_null() {
                                                        current_block = 18213573304738248343;
                                                        break;
                                                    }
                                                    ret = temp;
                                                }
                                                if *p as std::ffi::c_int >= 'a' as i32
                                                    && *p as std::ffi::c_int <= 'z' as i32
                                                    || *p as std::ffi::c_int >= 'A' as i32
                                                        && *p as std::ffi::c_int <= 'Z' as i32
                                                    || *p as std::ffi::c_int >= '0' as i32
                                                        && *p as std::ffi::c_int <= '9' as i32
                                                    || (*p as std::ffi::c_int == '-' as i32
                                                        || *p as std::ffi::c_int == '_' as i32
                                                        || *p as std::ffi::c_int == '.' as i32
                                                        || *p as std::ffi::c_int == '!' as i32
                                                        || *p as std::ffi::c_int == '~' as i32
                                                        || *p as std::ffi::c_int == '*' as i32
                                                        || *p as std::ffi::c_int == '\'' as i32
                                                        || *p as std::ffi::c_int == '(' as i32
                                                        || *p as std::ffi::c_int == ')' as i32)
                                                    || (*p as std::ffi::c_int == ';' as i32
                                                        || *p as std::ffi::c_int == '/' as i32
                                                        || *p as std::ffi::c_int == '?' as i32
                                                        || *p as std::ffi::c_int == ':' as i32
                                                        || *p as std::ffi::c_int == '@' as i32
                                                        || *p as std::ffi::c_int == '&' as i32
                                                        || *p as std::ffi::c_int == '=' as i32
                                                        || *p as std::ffi::c_int == '+' as i32
                                                        || *p as std::ffi::c_int == '$' as i32
                                                        || *p as std::ffi::c_int == ',' as i32
                                                        || *p as std::ffi::c_int == '[' as i32
                                                        || *p as std::ffi::c_int == ']' as i32)
                                                {
                                                    let fresh44 = p;
                                                    p = p.offset(1);
                                                    let fresh45 = len;
                                                    len = len + 1;
                                                    *ret.offset(fresh45 as isize) =
                                                        *fresh44 as xmlChar;
                                                } else {
                                                    let fresh46 = p;
                                                    p = p.offset(1);
                                                    let mut val_3: std::ffi::c_int = *(fresh46
                                                        as *mut std::ffi::c_uchar)
                                                        as std::ffi::c_int;
                                                    let mut hi_3: std::ffi::c_int =
                                                        val_3 / 0x10 as std::ffi::c_int;
                                                    let mut lo_3: std::ffi::c_int =
                                                        val_3 % 0x10 as std::ffi::c_int;
                                                    let fresh47 = len;
                                                    len = len + 1;
                                                    *ret.offset(fresh47 as isize) =
                                                        '%' as i32 as xmlChar;
                                                    let fresh48 = len;
                                                    len = len + 1;
                                                    *ret.offset(fresh48 as isize) = (hi_3
                                                        + (if hi_3 > 9 as std::ffi::c_int {
                                                            'A' as i32 - 10 as std::ffi::c_int
                                                        } else {
                                                            '0' as i32
                                                        }))
                                                        as xmlChar;
                                                    let fresh49 = len;
                                                    len = len + 1;
                                                    *ret.offset(fresh49 as isize) = (lo_3
                                                        + (if lo_3 > 9 as std::ffi::c_int {
                                                            'A' as i32 - 10 as std::ffi::c_int
                                                        } else {
                                                            '0' as i32
                                                        }))
                                                        as xmlChar;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 15321816652064063775;
                                }
                            }
                        }
                    }
                }
            }
            match current_block {
                18213573304738248343 => {}
                _ => {
                    if !((*uri).fragment).is_null() {
                        if len + 3 as std::ffi::c_int >= max {
                            temp = xmlSaveUriRealloc(ret, &mut max);
                            if temp.is_null() {
                                current_block = 18213573304738248343;
                            } else {
                                ret = temp;
                                current_block = 11227437541145425351;
                            }
                        } else {
                            current_block = 11227437541145425351;
                        }
                        match current_block {
                            18213573304738248343 => {}
                            _ => {
                                let fresh50 = len;
                                len = len + 1;
                                *ret.offset(fresh50 as isize) = '#' as i32 as xmlChar;
                                p = (*uri).fragment;
                                loop {
                                    if !(*p as std::ffi::c_int != 0 as std::ffi::c_int) {
                                        current_block = 6535105651042291885;
                                        break;
                                    }
                                    if len + 3 as std::ffi::c_int >= max {
                                        temp = xmlSaveUriRealloc(ret, &mut max);
                                        if temp.is_null() {
                                            current_block = 18213573304738248343;
                                            break;
                                        }
                                        ret = temp;
                                    }
                                    if *p as std::ffi::c_int >= 'a' as i32
                                        && *p as std::ffi::c_int <= 'z' as i32
                                        || *p as std::ffi::c_int >= 'A' as i32
                                            && *p as std::ffi::c_int <= 'Z' as i32
                                        || *p as std::ffi::c_int >= '0' as i32
                                            && *p as std::ffi::c_int <= '9' as i32
                                        || (*p as std::ffi::c_int == '-' as i32
                                            || *p as std::ffi::c_int == '_' as i32
                                            || *p as std::ffi::c_int == '.' as i32
                                            || *p as std::ffi::c_int == '!' as i32
                                            || *p as std::ffi::c_int == '~' as i32
                                            || *p as std::ffi::c_int == '*' as i32
                                            || *p as std::ffi::c_int == '\'' as i32
                                            || *p as std::ffi::c_int == '(' as i32
                                            || *p as std::ffi::c_int == ')' as i32)
                                        || (*p as std::ffi::c_int == ';' as i32
                                            || *p as std::ffi::c_int == '/' as i32
                                            || *p as std::ffi::c_int == '?' as i32
                                            || *p as std::ffi::c_int == ':' as i32
                                            || *p as std::ffi::c_int == '@' as i32
                                            || *p as std::ffi::c_int == '&' as i32
                                            || *p as std::ffi::c_int == '=' as i32
                                            || *p as std::ffi::c_int == '+' as i32
                                            || *p as std::ffi::c_int == '$' as i32
                                            || *p as std::ffi::c_int == ',' as i32
                                            || *p as std::ffi::c_int == '[' as i32
                                            || *p as std::ffi::c_int == ']' as i32)
                                    {
                                        let fresh51 = p;
                                        p = p.offset(1);
                                        let fresh52 = len;
                                        len = len + 1;
                                        *ret.offset(fresh52 as isize) = *fresh51 as xmlChar;
                                    } else {
                                        let fresh53 = p;
                                        p = p.offset(1);
                                        let mut val_4: std::ffi::c_int =
                                            *(fresh53 as *mut std::ffi::c_uchar) as std::ffi::c_int;
                                        let mut hi_4: std::ffi::c_int =
                                            val_4 / 0x10 as std::ffi::c_int;
                                        let mut lo_4: std::ffi::c_int =
                                            val_4 % 0x10 as std::ffi::c_int;
                                        let fresh54 = len;
                                        len = len + 1;
                                        *ret.offset(fresh54 as isize) = '%' as i32 as xmlChar;
                                        let fresh55 = len;
                                        len = len + 1;
                                        *ret.offset(fresh55 as isize) = (hi_4
                                            + (if hi_4 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                        let fresh56 = len;
                                        len = len + 1;
                                        *ret.offset(fresh56 as isize) = (lo_4
                                            + (if lo_4 > 9 as std::ffi::c_int {
                                                'A' as i32 - 10 as std::ffi::c_int
                                            } else {
                                                '0' as i32
                                            }))
                                            as xmlChar;
                                    }
                                }
                            }
                        }
                    } else {
                        current_block = 6535105651042291885;
                    }
                    match current_block {
                        18213573304738248343 => {}
                        _ => {
                            if len >= max {
                                temp = xmlSaveUriRealloc(ret, &mut max);
                                if temp.is_null() {
                                    current_block = 18213573304738248343;
                                } else {
                                    ret = temp;
                                    current_block = 18139099716546303047;
                                }
                            } else {
                                current_block = 18139099716546303047;
                            }
                            match current_block {
                                18213573304738248343 => {}
                                _ => {
                                    *ret.offset(len as isize) = 0 as xmlChar;
                                    return ret;
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "1333:1"]
pub unsafe extern "C" fn xmlPrintURI(mut stream: *mut FILE, mut uri: xmlURIPtr) {
    let mut out: *mut xmlChar = 0 as *mut xmlChar;
    out = xmlSaveUri(uri);
    if !out.is_null() {
        fprintf(
            stream,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            out as *mut std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(out as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "1350:1"]
unsafe extern "C" fn xmlCleanURI(mut uri: xmlURIPtr) {
    if uri.is_null() {
        return;
    }
    if !((*uri).scheme).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).scheme as *mut std::ffi::c_void);
    }
    (*uri).scheme = 0 as *mut std::ffi::c_char;
    if !((*uri).server).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).server as *mut std::ffi::c_void);
    }
    (*uri).server = 0 as *mut std::ffi::c_char;
    if !((*uri).user).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).user as *mut std::ffi::c_void);
    }
    (*uri).user = 0 as *mut std::ffi::c_char;
    if !((*uri).path).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
    }
    (*uri).path = 0 as *mut std::ffi::c_char;
    if !((*uri).fragment).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).fragment as *mut std::ffi::c_void);
    }
    (*uri).fragment = 0 as *mut std::ffi::c_char;
    if !((*uri).opaque).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).opaque as *mut std::ffi::c_void);
    }
    (*uri).opaque = 0 as *mut std::ffi::c_char;
    if !((*uri).authority).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).authority as *mut std::ffi::c_void);
    }
    (*uri).authority = 0 as *mut std::ffi::c_char;
    if !((*uri).query).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).query as *mut std::ffi::c_void);
    }
    (*uri).query = 0 as *mut std::ffi::c_char;
    if !((*uri).query_raw).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).query_raw as *mut std::ffi::c_void);
    }
    (*uri).query_raw = 0 as *mut std::ffi::c_char;
}
#[no_mangle]
#[c2rust::src_loc = "1380:1"]
pub unsafe extern "C" fn xmlFreeURI(mut uri: xmlURIPtr) {
    if uri.is_null() {
        return;
    }
    if !((*uri).scheme).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).scheme as *mut std::ffi::c_void);
    }
    if !((*uri).server).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).server as *mut std::ffi::c_void);
    }
    if !((*uri).user).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).user as *mut std::ffi::c_void);
    }
    if !((*uri).path).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).path as *mut std::ffi::c_void);
    }
    if !((*uri).fragment).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).fragment as *mut std::ffi::c_void);
    }
    if !((*uri).opaque).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).opaque as *mut std::ffi::c_void);
    }
    if !((*uri).authority).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).authority as *mut std::ffi::c_void);
    }
    if !((*uri).query).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).query as *mut std::ffi::c_void);
    }
    if !((*uri).query_raw).is_null() {
        xmlFree.expect("non-null function pointer")((*uri).query_raw as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(uri as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1413:1"]
pub unsafe extern "C" fn xmlNormalizeURIPath(mut path: *mut std::ffi::c_char) -> std::ffi::c_int {
    let mut cur: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut out: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    if path.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = path;
    while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32 {
        cur = cur.offset(1);
        cur;
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32 {
        return 0 as std::ffi::c_int;
    }
    out = cur;
    's_32: while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '\0' as i32 {
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        {
            cur = cur.offset(2 as std::ffi::c_int as isize);
            while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32 {
                cur = cur.offset(1);
                cur;
            }
        } else {
            if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32
            {
                break;
            }
            while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '/' as i32 {
                if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32 {
                    break 's_32;
                }
                let fresh57 = cur;
                cur = cur.offset(1);
                let fresh58 = out;
                out = out.offset(1);
                *fresh58.offset(0 as std::ffi::c_int as isize) =
                    *fresh57.offset(0 as std::ffi::c_int as isize);
            }
            while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
            {
                cur = cur.offset(1);
                cur;
            }
            let fresh59 = cur;
            cur = cur.offset(1);
            let fresh60 = out;
            out = out.offset(1);
            *fresh60.offset(0 as std::ffi::c_int as isize) =
                *fresh59.offset(0 as std::ffi::c_int as isize);
        }
    }
    *out.offset(0 as std::ffi::c_int as isize) = '\0' as i32 as std::ffi::c_char;
    cur = path;
    while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32 {
        cur = cur.offset(1);
        cur;
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32 {
        return 0 as std::ffi::c_int;
    }
    loop {
        let mut segp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
        let mut tmp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
        segp = cur;
        while *segp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '/' as i32
            && *segp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '\0' as i32
        {
            segp = segp.offset(1);
            segp;
        }
        if *segp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32 {
            break;
        }
        segp = segp.offset(1);
        segp;
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            && segp == cur.offset(3 as std::ffi::c_int as isize)
            || (*segp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '.' as i32
                || *segp.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != '.' as i32
                || *segp.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int != '/' as i32
                    && *segp.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        != '\0' as i32)
        {
            cur = segp;
        } else if *segp.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32 {
            *cur.offset(0 as std::ffi::c_int as isize) = '\0' as i32 as std::ffi::c_char;
            break;
        } else {
            tmp = cur;
            segp = segp.offset(3 as std::ffi::c_int as isize);
            loop {
                let fresh61 = segp;
                segp = segp.offset(1);
                let fresh62 = tmp;
                tmp = tmp.offset(1);
                *fresh62 = *fresh61;
                if !(*fresh62 as std::ffi::c_int != 0 as std::ffi::c_int) {
                    break;
                }
            }
            segp = cur;
            while segp > path && {
                segp = segp.offset(-1);
                *segp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
            } {}
            if segp == path {
                continue;
            }
            cur = segp;
            while cur > path
                && *cur.offset(-(1 as std::ffi::c_int) as isize) as std::ffi::c_int != '/' as i32
            {
                cur = cur.offset(-1);
                cur;
            }
        }
    }
    *out.offset(0 as std::ffi::c_int as isize) = '\0' as i32 as std::ffi::c_char;
    if *path.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32 {
        cur = path;
        while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            && (*cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
                || *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == '\0' as i32)
        {
            cur = cur.offset(3 as std::ffi::c_int as isize);
        }
        if cur != path {
            out = path;
            while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '\0' as i32 {
                let fresh63 = cur;
                cur = cur.offset(1);
                let fresh64 = out;
                out = out.offset(1);
                *fresh64.offset(0 as std::ffi::c_int as isize) =
                    *fresh63.offset(0 as std::ffi::c_int as isize);
            }
            *out.offset(0 as std::ffi::c_int as isize) = 0 as std::ffi::c_char;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1591:1"]
unsafe extern "C" fn is_hex(mut c: std::ffi::c_char) -> std::ffi::c_int {
    if c as std::ffi::c_int >= '0' as i32 && c as std::ffi::c_int <= '9' as i32
        || c as std::ffi::c_int >= 'a' as i32 && c as std::ffi::c_int <= 'f' as i32
        || c as std::ffi::c_int >= 'A' as i32 && c as std::ffi::c_int <= 'F' as i32
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1613:1"]
pub unsafe extern "C" fn xmlURIUnescapeString(
    mut str: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
    mut target: *mut std::ffi::c_char,
) -> *mut std::ffi::c_char {
    let mut ret: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut out: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut in_0: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if str.is_null() {
        return 0 as *mut std::ffi::c_char;
    }
    if len <= 0 as std::ffi::c_int {
        len = strlen(str) as std::ffi::c_int;
    }
    if len < 0 as std::ffi::c_int {
        return 0 as *mut std::ffi::c_char;
    }
    if target.is_null() {
        ret = xmlMallocAtomic.expect("non-null function pointer")(
            (len + 1 as std::ffi::c_int) as size_t,
        ) as *mut std::ffi::c_char;
        if ret.is_null() {
            xmlURIErrMemory(b"unescaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            return 0 as *mut std::ffi::c_char;
        }
    } else {
        ret = target;
    }
    in_0 = str;
    out = ret;
    while len > 0 as std::ffi::c_int {
        if len > 2 as std::ffi::c_int
            && *in_0 as std::ffi::c_int == '%' as i32
            && is_hex(*in_0.offset(1 as std::ffi::c_int as isize)) != 0
            && is_hex(*in_0.offset(2 as std::ffi::c_int as isize)) != 0
        {
            in_0 = in_0.offset(1);
            in_0;
            if *in_0 as std::ffi::c_int >= '0' as i32 && *in_0 as std::ffi::c_int <= '9' as i32 {
                *out = (*in_0 as std::ffi::c_int - '0' as i32) as std::ffi::c_char;
            } else if *in_0 as std::ffi::c_int >= 'a' as i32
                && *in_0 as std::ffi::c_int <= 'f' as i32
            {
                *out = (*in_0 as std::ffi::c_int - 'a' as i32 + 10 as std::ffi::c_int)
                    as std::ffi::c_char;
            } else if *in_0 as std::ffi::c_int >= 'A' as i32
                && *in_0 as std::ffi::c_int <= 'F' as i32
            {
                *out = (*in_0 as std::ffi::c_int - 'A' as i32 + 10 as std::ffi::c_int)
                    as std::ffi::c_char;
            }
            in_0 = in_0.offset(1);
            in_0;
            if *in_0 as std::ffi::c_int >= '0' as i32 && *in_0 as std::ffi::c_int <= '9' as i32 {
                *out = (*out as std::ffi::c_int * 16 as std::ffi::c_int
                    + (*in_0 as std::ffi::c_int - '0' as i32))
                    as std::ffi::c_char;
            } else if *in_0 as std::ffi::c_int >= 'a' as i32
                && *in_0 as std::ffi::c_int <= 'f' as i32
            {
                *out = (*out as std::ffi::c_int * 16 as std::ffi::c_int
                    + (*in_0 as std::ffi::c_int - 'a' as i32)
                    + 10 as std::ffi::c_int) as std::ffi::c_char;
            } else if *in_0 as std::ffi::c_int >= 'A' as i32
                && *in_0 as std::ffi::c_int <= 'F' as i32
            {
                *out = (*out as std::ffi::c_int * 16 as std::ffi::c_int
                    + (*in_0 as std::ffi::c_int - 'A' as i32)
                    + 10 as std::ffi::c_int) as std::ffi::c_char;
            }
            in_0 = in_0.offset(1);
            in_0;
            len -= 3 as std::ffi::c_int;
            out = out.offset(1);
            out;
        } else {
            let fresh65 = in_0;
            in_0 = in_0.offset(1);
            let fresh66 = out;
            out = out.offset(1);
            *fresh66 = *fresh65;
            len -= 1;
            len;
        }
    }
    *out = 0 as std::ffi::c_char;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1671:1"]
pub unsafe extern "C" fn xmlURIEscapeStr(
    mut str: *const xmlChar,
    mut list: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut ch: xmlChar = 0;
    let mut temp: *mut xmlChar = 0 as *mut xmlChar;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut len: std::ffi::c_int = 0;
    let mut out: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *mut xmlChar;
    }
    if *str.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return xmlStrdup(str);
    }
    len = xmlStrlen(str);
    if !(len > 0 as std::ffi::c_int) {
        return 0 as *mut xmlChar;
    }
    len += 20 as std::ffi::c_int;
    ret = xmlMallocAtomic.expect("non-null function pointer")(len as size_t) as *mut xmlChar;
    if ret.is_null() {
        xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    in_0 = str;
    out = 0 as std::ffi::c_int;
    while *in_0 as std::ffi::c_int != 0 as std::ffi::c_int {
        if len - out <= 3 as std::ffi::c_int {
            temp = xmlSaveUriRealloc(ret, &mut len);
            if temp.is_null() {
                xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            ret = temp;
        }
        ch = *in_0;
        if ch as std::ffi::c_int != '@' as i32
            && !(ch as std::ffi::c_int >= 'a' as i32 && ch as std::ffi::c_int <= 'z' as i32
                || ch as std::ffi::c_int >= 'A' as i32 && ch as std::ffi::c_int <= 'Z' as i32
                || ch as std::ffi::c_int >= '0' as i32 && ch as std::ffi::c_int <= '9' as i32
                || (ch as std::ffi::c_int == '-' as i32
                    || ch as std::ffi::c_int == '_' as i32
                    || ch as std::ffi::c_int == '.' as i32
                    || ch as std::ffi::c_int == '!' as i32
                    || ch as std::ffi::c_int == '~' as i32
                    || ch as std::ffi::c_int == '*' as i32
                    || ch as std::ffi::c_int == '\'' as i32
                    || ch as std::ffi::c_int == '(' as i32
                    || ch as std::ffi::c_int == ')' as i32))
            && (xmlStrchr(list, ch)).is_null()
        {
            let mut val: std::ffi::c_uchar = 0;
            let fresh67 = out;
            out = out + 1;
            *ret.offset(fresh67 as isize) = '%' as i32 as xmlChar;
            val = (ch as std::ffi::c_int >> 4 as std::ffi::c_int) as std::ffi::c_uchar;
            if val as std::ffi::c_int <= 9 as std::ffi::c_int {
                let fresh68 = out;
                out = out + 1;
                *ret.offset(fresh68 as isize) = ('0' as i32 + val as std::ffi::c_int) as xmlChar;
            } else {
                let fresh69 = out;
                out = out + 1;
                *ret.offset(fresh69 as isize) =
                    ('A' as i32 + val as std::ffi::c_int - 0xa as std::ffi::c_int) as xmlChar;
            }
            val = (ch as std::ffi::c_int & 0xf as std::ffi::c_int) as std::ffi::c_uchar;
            if val as std::ffi::c_int <= 9 as std::ffi::c_int {
                let fresh70 = out;
                out = out + 1;
                *ret.offset(fresh70 as isize) = ('0' as i32 + val as std::ffi::c_int) as xmlChar;
            } else {
                let fresh71 = out;
                out = out + 1;
                *ret.offset(fresh71 as isize) =
                    ('A' as i32 + val as std::ffi::c_int - 0xa as std::ffi::c_int) as xmlChar;
            }
            in_0 = in_0.offset(1);
            in_0;
        } else {
            let fresh72 = in_0;
            in_0 = in_0.offset(1);
            let fresh73 = out;
            out = out + 1;
            *ret.offset(fresh73 as isize) = *fresh72;
        }
    }
    *ret.offset(out as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1744:1"]
pub unsafe extern "C" fn xmlURIEscape(mut str: *const xmlChar) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut segment: *mut xmlChar = 0 as *mut xmlChar;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut ret2: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *mut xmlChar;
    }
    uri = xmlCreateURI();
    if !uri.is_null() {
        (*uri).cleanup = 1 as std::ffi::c_int;
        ret2 = xmlParseURIReference(uri, str as *const std::ffi::c_char);
        if ret2 != 0 {
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
    }
    if uri.is_null() {
        return 0 as *mut xmlChar;
    }
    ret = 0 as *mut xmlChar;
    if !((*uri).scheme).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).scheme as *mut xmlChar,
            b"+-.\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(ret, segment);
        ret = xmlStrcat(
            ret,
            b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).authority).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).authority as *mut xmlChar,
            b"/?;:@\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(
            ret,
            b"//\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).user).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).user as *mut xmlChar,
            b";:&=+$,\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(
            ret,
            b"//\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, segment);
        ret = xmlStrcat(
            ret,
            b"@\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).server).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).server as *mut xmlChar,
            b"/?;:@\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        if ((*uri).user).is_null() {
            ret = xmlStrcat(
                ret,
                b"//\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if (*uri).port != 0 {
        let mut port: [xmlChar; 10] = [0; 10];
        snprintf(
            port.as_mut_ptr() as *mut std::ffi::c_char,
            10 as size_t,
            b"%d\0" as *const u8 as *const std::ffi::c_char,
            (*uri).port,
        );
        ret = xmlStrcat(
            ret,
            b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, port.as_mut_ptr());
    }
    if !((*uri).path).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).path as *mut xmlChar,
            b":@&=+$,/?;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).query_raw).is_null() {
        ret = xmlStrcat(
            ret,
            b"?\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, (*uri).query_raw as *mut xmlChar);
    } else if !((*uri).query).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).query as *mut xmlChar,
            b";/?:@&=+,$\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(
            ret,
            b"?\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).opaque).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).opaque as *mut xmlChar,
            b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    if !((*uri).fragment).is_null() {
        segment = xmlURIEscapeStr(
            (*uri).fragment as *mut xmlChar,
            b"#\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if segment.is_null() {
            xmlURIErrMemory(b"escaping URI value\n\0" as *const u8 as *const std::ffi::c_char);
            xmlFreeURI(uri);
            return 0 as *mut xmlChar;
        }
        ret = xmlStrcat(
            ret,
            b"#\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        ret = xmlStrcat(ret, segment);
        xmlFree.expect("non-null function pointer")(segment as *mut std::ffi::c_void);
    }
    xmlFreeURI(uri);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1883:1"]
pub unsafe extern "C" fn xmlBuildURI(
    mut URI: *const xmlChar,
    mut base: *const xmlChar,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut indx: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_int = 0;
    let mut out: std::ffi::c_int = 0;
    let mut ref_0: xmlURIPtr = 0 as xmlURIPtr;
    let mut bas: xmlURIPtr = 0 as xmlURIPtr;
    let mut res: xmlURIPtr = 0 as xmlURIPtr;
    if URI.is_null() {
        ret = -(1 as std::ffi::c_int);
        current_block = 17216689946888361452;
    } else if *URI != 0 {
        ref_0 = xmlCreateURI();
        if ref_0.is_null() {
            current_block = 4819567083603623205;
        } else {
            ret = xmlParseURIReference(ref_0, URI as *const std::ffi::c_char);
            current_block = 17216689946888361452;
        }
    } else {
        ret = 0 as std::ffi::c_int;
        current_block = 17216689946888361452;
    }
    match current_block {
        17216689946888361452 => {
            if !(ret != 0 as std::ffi::c_int) {
                if !ref_0.is_null() && !((*ref_0).scheme).is_null() {
                    val = xmlStrdup(URI);
                } else {
                    if base.is_null() {
                        ret = -(1 as std::ffi::c_int);
                        current_block = 13056961889198038528;
                    } else {
                        bas = xmlCreateURI();
                        if bas.is_null() {
                            current_block = 4819567083603623205;
                        } else {
                            ret = xmlParseURIReference(bas, base as *const std::ffi::c_char);
                            current_block = 13056961889198038528;
                        }
                    }
                    match current_block {
                        4819567083603623205 => {}
                        _ => {
                            if ret != 0 as std::ffi::c_int {
                                if !ref_0.is_null() {
                                    val = xmlSaveUri(ref_0);
                                }
                            } else if ref_0.is_null() {
                                if !((*bas).fragment).is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        (*bas).fragment as *mut std::ffi::c_void,
                                    );
                                    (*bas).fragment = 0 as *mut std::ffi::c_char;
                                }
                                val = xmlSaveUri(bas);
                            } else {
                                res = xmlCreateURI();
                                if !res.is_null() {
                                    if ((*ref_0).scheme).is_null()
                                        && ((*ref_0).path).is_null()
                                        && (((*ref_0).authority).is_null()
                                            && ((*ref_0).server).is_null())
                                    {
                                        if !((*bas).scheme).is_null() {
                                            (*res).scheme = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).scheme
                                            );
                                        }
                                        if !((*bas).authority).is_null() {
                                            (*res).authority = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).authority,
                                            );
                                        } else if !((*bas).server).is_null()
                                            || (*bas).port == -(1 as std::ffi::c_int)
                                        {
                                            if !((*bas).server).is_null() {
                                                (*res).server = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*bas).server,
                                                );
                                            }
                                            if !((*bas).user).is_null() {
                                                (*res).user = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*bas).user,
                                                );
                                            }
                                            (*res).port = (*bas).port;
                                        }
                                        if !((*bas).path).is_null() {
                                            (*res).path = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).path
                                            );
                                        }
                                        if !((*ref_0).query_raw).is_null() {
                                            (*res).query_raw = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).query_raw,
                                            );
                                        } else if !((*ref_0).query).is_null() {
                                            (*res).query = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).query,
                                            );
                                        } else if !((*bas).query_raw).is_null() {
                                            (*res).query_raw = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).query_raw,
                                            );
                                        } else if !((*bas).query).is_null() {
                                            (*res).query = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).query
                                            );
                                        }
                                        if !((*ref_0).fragment).is_null() {
                                            (*res).fragment = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).fragment,
                                            );
                                        }
                                        current_block = 17660813118104547287;
                                    } else if !((*ref_0).scheme).is_null() {
                                        val = xmlSaveUri(ref_0);
                                        current_block = 4819567083603623205;
                                    } else {
                                        if !((*bas).scheme).is_null() {
                                            (*res).scheme = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*bas).scheme
                                            );
                                        }
                                        if !((*ref_0).query_raw).is_null() {
                                            (*res).query_raw = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).query_raw,
                                            );
                                        } else if !((*ref_0).query).is_null() {
                                            (*res).query = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).query,
                                            );
                                        }
                                        if !((*ref_0).fragment).is_null() {
                                            (*res).fragment = xmlMemStrdup
                                                .expect("non-null function pointer")(
                                                (*ref_0).fragment,
                                            );
                                        }
                                        if !((*ref_0).authority).is_null()
                                            || !((*ref_0).server).is_null()
                                        {
                                            if !((*ref_0).authority).is_null() {
                                                (*res).authority = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*ref_0).authority,
                                                );
                                            } else {
                                                (*res).server = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*ref_0).server,
                                                );
                                                if !((*ref_0).user).is_null() {
                                                    (*res).user = xmlMemStrdup
                                                        .expect("non-null function pointer")(
                                                        (*ref_0).user,
                                                    );
                                                }
                                                (*res).port = (*ref_0).port;
                                            }
                                            if !((*ref_0).path).is_null() {
                                                (*res).path = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*ref_0).path,
                                                );
                                            }
                                            current_block = 17660813118104547287;
                                        } else {
                                            if !((*bas).authority).is_null() {
                                                (*res).authority = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*bas).authority,
                                                );
                                            } else if !((*bas).server).is_null()
                                                || (*bas).port == -(1 as std::ffi::c_int)
                                            {
                                                if !((*bas).server).is_null() {
                                                    (*res).server = xmlMemStrdup
                                                        .expect("non-null function pointer")(
                                                        (*bas).server,
                                                    );
                                                }
                                                if !((*bas).user).is_null() {
                                                    (*res).user = xmlMemStrdup
                                                        .expect("non-null function pointer")(
                                                        (*bas).user,
                                                    );
                                                }
                                                (*res).port = (*bas).port;
                                            }
                                            if !((*ref_0).path).is_null()
                                                && *((*ref_0).path)
                                                    .offset(0 as std::ffi::c_int as isize)
                                                    as std::ffi::c_int
                                                    == '/' as i32
                                            {
                                                (*res).path = xmlMemStrdup
                                                    .expect("non-null function pointer")(
                                                    (*ref_0).path,
                                                );
                                                current_block = 17660813118104547287;
                                            } else {
                                                len = 2 as std::ffi::c_int;
                                                if !((*ref_0).path).is_null() {
                                                    len = (len as size_t)
                                                        .wrapping_add(strlen((*ref_0).path))
                                                        as std::ffi::c_int
                                                        as std::ffi::c_int;
                                                }
                                                if !((*bas).path).is_null() {
                                                    len = (len as size_t)
                                                        .wrapping_add(strlen((*bas).path))
                                                        as std::ffi::c_int
                                                        as std::ffi::c_int;
                                                }
                                                (*res).path = xmlMallocAtomic
                                                    .expect("non-null function pointer")(
                                                    len as size_t,
                                                )
                                                    as *mut std::ffi::c_char;
                                                if ((*res).path).is_null() {
                                                    xmlURIErrMemory(
                                                        b"resolving URI against base\n\0"
                                                            as *const u8
                                                            as *const std::ffi::c_char,
                                                    );
                                                    current_block = 4819567083603623205;
                                                } else {
                                                    *((*res).path)
                                                        .offset(0 as std::ffi::c_int as isize) =
                                                        0 as std::ffi::c_char;
                                                    cur = 0 as std::ffi::c_int;
                                                    out = 0 as std::ffi::c_int;
                                                    if !((*bas).path).is_null() {
                                                        while *((*bas).path).offset(cur as isize)
                                                            as std::ffi::c_int
                                                            != 0 as std::ffi::c_int
                                                        {
                                                            while *((*bas).path)
                                                                .offset(cur as isize)
                                                                as std::ffi::c_int
                                                                != 0 as std::ffi::c_int
                                                                && *((*bas).path)
                                                                    .offset(cur as isize)
                                                                    as std::ffi::c_int
                                                                    != '/' as i32
                                                            {
                                                                cur += 1;
                                                                cur;
                                                            }
                                                            if *((*bas).path).offset(cur as isize)
                                                                as std::ffi::c_int
                                                                == 0 as std::ffi::c_int
                                                            {
                                                                break;
                                                            }
                                                            cur += 1;
                                                            cur;
                                                            while out < cur {
                                                                *((*res).path)
                                                                    .offset(out as isize) =
                                                                    *((*bas).path)
                                                                        .offset(out as isize);
                                                                out += 1;
                                                                out;
                                                            }
                                                        }
                                                    }
                                                    *((*res).path).offset(out as isize) =
                                                        0 as std::ffi::c_char;
                                                    if !((*ref_0).path).is_null()
                                                        && *((*ref_0).path)
                                                            .offset(0 as std::ffi::c_int as isize)
                                                            as std::ffi::c_int
                                                            != 0 as std::ffi::c_int
                                                    {
                                                        indx = 0 as std::ffi::c_int;
                                                        if out == 0 as std::ffi::c_int
                                                            && !((*bas).server).is_null()
                                                        {
                                                            let fresh74 = out;
                                                            out = out + 1;
                                                            *((*res).path)
                                                                .offset(fresh74 as isize) =
                                                                '/' as i32 as std::ffi::c_char;
                                                        }
                                                        while *((*ref_0).path).offset(indx as isize)
                                                            as std::ffi::c_int
                                                            != 0 as std::ffi::c_int
                                                        {
                                                            let fresh75 = indx;
                                                            indx = indx + 1;
                                                            let fresh76 = out;
                                                            out = out + 1;
                                                            *((*res).path)
                                                                .offset(fresh76 as isize) =
                                                                *((*ref_0).path)
                                                                    .offset(fresh75 as isize);
                                                        }
                                                    }
                                                    *((*res).path).offset(out as isize) =
                                                        0 as std::ffi::c_char;
                                                    xmlNormalizeURIPath((*res).path);
                                                    current_block = 17660813118104547287;
                                                }
                                            }
                                        }
                                    }
                                    match current_block {
                                        4819567083603623205 => {}
                                        _ => {
                                            val = xmlSaveUri(res);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if !ref_0.is_null() {
        xmlFreeURI(ref_0);
    }
    if !bas.is_null() {
        xmlFreeURI(bas);
    }
    if !res.is_null() {
        xmlFreeURI(res);
    }
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "2164:1"]
pub unsafe extern "C" fn xmlBuildRelativeURI(
    mut URI: *const xmlChar,
    mut base: *const xmlChar,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_int = 0;
    let mut ix: std::ffi::c_int = 0;
    let mut nbslash: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    let mut ref_0: xmlURIPtr = 0 as xmlURIPtr;
    let mut bas: xmlURIPtr = 0 as xmlURIPtr;
    let mut bptr: *mut xmlChar = 0 as *mut xmlChar;
    let mut uptr: *mut xmlChar = 0 as *mut xmlChar;
    let mut vptr: *mut xmlChar = 0 as *mut xmlChar;
    let mut remove_path: std::ffi::c_int = 0 as std::ffi::c_int;
    if URI.is_null() || *URI as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ref_0 = xmlCreateURI();
    if ref_0.is_null() {
        return 0 as *mut xmlChar;
    }
    if *URI.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '.' as i32 {
        ret = xmlParseURIReference(ref_0, URI as *const std::ffi::c_char);
        if ret != 0 as std::ffi::c_int {
            current_block = 5225112801939933961;
        } else {
            current_block = 2868539653012386629;
        }
    } else {
        (*ref_0).path = xmlStrdup(URI) as *mut std::ffi::c_char;
        current_block = 2868539653012386629;
    }
    match current_block {
        2868539653012386629 => {
            if base.is_null() || *base as std::ffi::c_int == 0 as std::ffi::c_int {
                val = xmlStrdup(URI);
            } else {
                bas = xmlCreateURI();
                if !bas.is_null() {
                    if *base.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '.' as i32
                    {
                        ret = xmlParseURIReference(bas, base as *const std::ffi::c_char);
                        if ret != 0 as std::ffi::c_int {
                            current_block = 5225112801939933961;
                        } else {
                            current_block = 6009453772311597924;
                        }
                    } else {
                        (*bas).path = xmlStrdup(base) as *mut std::ffi::c_char;
                        current_block = 6009453772311597924;
                    }
                    match current_block {
                        5225112801939933961 => {}
                        _ => {
                            if !((*ref_0).scheme).is_null()
                                && (((*bas).scheme).is_null()
                                    || xmlStrcmp(
                                        (*bas).scheme as *mut xmlChar,
                                        (*ref_0).scheme as *mut xmlChar,
                                    ) != 0
                                    || xmlStrcmp(
                                        (*bas).server as *mut xmlChar,
                                        (*ref_0).server as *mut xmlChar,
                                    ) != 0)
                            {
                                val = xmlStrdup(URI);
                            } else if xmlStrEqual(
                                (*bas).path as *mut xmlChar,
                                (*ref_0).path as *mut xmlChar,
                            ) != 0
                            {
                                val = xmlStrdup(
                                    b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                );
                            } else if ((*bas).path).is_null() {
                                val = xmlStrdup((*ref_0).path as *mut xmlChar);
                            } else {
                                if ((*ref_0).path).is_null() {
                                    (*ref_0).path = b"/\0" as *const u8 as *const std::ffi::c_char
                                        as *mut std::ffi::c_char;
                                    remove_path = 1 as std::ffi::c_int;
                                }
                                bptr = (*bas).path as *mut xmlChar;
                                let mut rptr: *mut xmlChar = (*ref_0).path as *mut xmlChar;
                                let mut pos: std::ffi::c_int = 0 as std::ffi::c_int;
                                if *rptr as std::ffi::c_int == '.' as i32
                                    && *rptr.offset(1 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        == '/' as i32
                                {
                                    rptr = rptr.offset(2 as std::ffi::c_int as isize);
                                }
                                if *bptr as std::ffi::c_int == '.' as i32
                                    && *bptr.offset(1 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        == '/' as i32
                                {
                                    bptr = bptr.offset(2 as std::ffi::c_int as isize);
                                } else if *bptr as std::ffi::c_int == '/' as i32
                                    && *rptr as std::ffi::c_int != '/' as i32
                                {
                                    bptr = bptr.offset(1);
                                    bptr;
                                }
                                while *bptr.offset(pos as isize) as std::ffi::c_int
                                    == *rptr.offset(pos as isize) as std::ffi::c_int
                                    && *bptr.offset(pos as isize) as std::ffi::c_int
                                        != 0 as std::ffi::c_int
                                {
                                    pos += 1;
                                    pos;
                                }
                                if *bptr.offset(pos as isize) as std::ffi::c_int
                                    == *rptr.offset(pos as isize) as std::ffi::c_int
                                {
                                    val = xmlStrdup(
                                        b"\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                } else {
                                    ix = pos;
                                    while ix > 0 as std::ffi::c_int {
                                        if *rptr.offset((ix - 1 as std::ffi::c_int) as isize)
                                            as std::ffi::c_int
                                            == '/' as i32
                                        {
                                            break;
                                        }
                                        ix -= 1;
                                        ix;
                                    }
                                    uptr = &mut *rptr.offset(ix as isize) as *mut xmlChar;
                                    while *bptr.offset(ix as isize) as std::ffi::c_int
                                        != 0 as std::ffi::c_int
                                    {
                                        if *bptr.offset(ix as isize) as std::ffi::c_int
                                            == '/' as i32
                                        {
                                            nbslash += 1;
                                            nbslash;
                                        }
                                        ix += 1;
                                        ix;
                                    }
                                    if nbslash == 0 as std::ffi::c_int
                                        && *uptr.offset(0 as std::ffi::c_int as isize) == 0
                                    {
                                        val = xmlStrdup(
                                            b"./\0" as *const u8 as *const std::ffi::c_char
                                                as *mut xmlChar,
                                        );
                                    } else {
                                        len = xmlStrlen(uptr) + 1 as std::ffi::c_int;
                                        if nbslash == 0 as std::ffi::c_int {
                                            if !uptr.is_null() {
                                                val = xmlURIEscapeStr(
                                                    uptr,
                                                    b"/;&=+$,\0" as *const u8
                                                        as *const std::ffi::c_char
                                                        as *mut xmlChar,
                                                );
                                            }
                                        } else {
                                            val = xmlMalloc.expect("non-null function pointer")(
                                                (len + 3 as std::ffi::c_int * nbslash) as size_t,
                                            )
                                                as *mut xmlChar;
                                            if val.is_null() {
                                                xmlURIErrMemory(
                                                    b"building relative URI\n\0" as *const u8
                                                        as *const std::ffi::c_char,
                                                );
                                            } else {
                                                vptr = val;
                                                while nbslash > 0 as std::ffi::c_int {
                                                    let fresh77 = vptr;
                                                    vptr = vptr.offset(1);
                                                    *fresh77 = '.' as i32 as xmlChar;
                                                    let fresh78 = vptr;
                                                    vptr = vptr.offset(1);
                                                    *fresh78 = '.' as i32 as xmlChar;
                                                    let fresh79 = vptr;
                                                    vptr = vptr.offset(1);
                                                    *fresh79 = '/' as i32 as xmlChar;
                                                    nbslash -= 1;
                                                    nbslash;
                                                }
                                                if !uptr.is_null() {
                                                    if vptr > val
                                                        && len > 0 as std::ffi::c_int
                                                        && *uptr
                                                            .offset(0 as std::ffi::c_int as isize)
                                                            as std::ffi::c_int
                                                            == '/' as i32
                                                        && *vptr.offset(
                                                            -(1 as std::ffi::c_int) as isize,
                                                        )
                                                            as std::ffi::c_int
                                                            == '/' as i32
                                                    {
                                                        memcpy(
                                                            vptr as *mut std::ffi::c_void,
                                                            uptr.offset(
                                                                1 as std::ffi::c_int as isize,
                                                            )
                                                                as *const std::ffi::c_void,
                                                            (len - 1 as std::ffi::c_int) as size_t,
                                                        );
                                                        *vptr.offset(
                                                            (len - 2 as std::ffi::c_int) as isize,
                                                        ) = 0 as xmlChar;
                                                    } else {
                                                        memcpy(
                                                            vptr as *mut std::ffi::c_void,
                                                            uptr as *const std::ffi::c_void,
                                                            len as size_t,
                                                        );
                                                        *vptr.offset(
                                                            (len - 1 as std::ffi::c_int) as isize,
                                                        ) = 0 as xmlChar;
                                                    }
                                                } else {
                                                    *vptr.offset(
                                                        (len - 1 as std::ffi::c_int) as isize,
                                                    ) = 0 as xmlChar;
                                                }
                                                vptr = val;
                                                val = xmlURIEscapeStr(
                                                    vptr,
                                                    b"/;&=+$,\0" as *const u8
                                                        as *const std::ffi::c_char
                                                        as *mut xmlChar,
                                                );
                                                xmlFree.expect("non-null function pointer")(
                                                    vptr as *mut std::ffi::c_void,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if remove_path != 0 as std::ffi::c_int {
        (*ref_0).path = 0 as *mut std::ffi::c_char;
    }
    if !ref_0.is_null() {
        xmlFreeURI(ref_0);
    }
    if !bas.is_null() {
        xmlFreeURI(bas);
    }
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "2371:1"]
pub unsafe extern "C" fn xmlCanonicPath(mut path: *const xmlChar) -> *mut xmlChar {
    let mut current_block: u64;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut absuri: *const xmlChar = 0 as *const xmlChar;
    if path.is_null() {
        return 0 as *mut xmlChar;
    }
    if *path.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        && *path.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        && *path.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int != '/' as i32
    {
        path = path.offset(1);
        path;
    }
    uri = xmlParseURI(path as *const std::ffi::c_char);
    if !uri.is_null() {
        xmlFreeURI(uri);
        return xmlStrdup(path);
    }
    absuri = xmlStrstr(
        path,
        b"://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if !absuri.is_null() {
        let mut l: std::ffi::c_int = 0;
        let mut j: std::ffi::c_int = 0;
        let mut c: std::ffi::c_uchar = 0;
        let mut escURI: *mut xmlChar = 0 as *mut xmlChar;
        l = absuri.offset_from(path) as std::ffi::c_long as std::ffi::c_int;
        if !(l <= 0 as std::ffi::c_int || l > 20 as std::ffi::c_int) {
            j = 0 as std::ffi::c_int;
            loop {
                if !(j < l) {
                    current_block = 8236137900636309791;
                    break;
                }
                c = *path.offset(j as isize) as std::ffi::c_uchar;
                if !(c as std::ffi::c_int >= 'a' as i32 && c as std::ffi::c_int <= 'z' as i32
                    || c as std::ffi::c_int >= 'A' as i32 && c as std::ffi::c_int <= 'Z' as i32)
                {
                    current_block = 2320467769145942290;
                    break;
                }
                j += 1;
                j;
            }
            match current_block {
                2320467769145942290 => {}
                _ => {
                    escURI = xmlURIEscapeStr(
                        path,
                        b":/?_.#&;=\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if !escURI.is_null() {
                        uri = xmlParseURI(escURI as *const std::ffi::c_char);
                        if !uri.is_null() {
                            xmlFreeURI(uri);
                            return escURI;
                        }
                        xmlFree.expect("non-null function pointer")(
                            escURI as *mut std::ffi::c_void,
                        );
                    }
                }
            }
        }
    }
    ret = xmlStrdup(path);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2512:1"]
pub unsafe extern "C" fn xmlPathToURI(mut path: *const xmlChar) -> *mut xmlChar {
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut temp: xmlURI = _xmlURI {
        scheme: 0 as *mut std::ffi::c_char,
        opaque: 0 as *mut std::ffi::c_char,
        authority: 0 as *mut std::ffi::c_char,
        server: 0 as *mut std::ffi::c_char,
        user: 0 as *mut std::ffi::c_char,
        port: 0,
        path: 0 as *mut std::ffi::c_char,
        query: 0 as *mut std::ffi::c_char,
        fragment: 0 as *mut std::ffi::c_char,
        cleanup: 0,
        query_raw: 0 as *mut std::ffi::c_char,
    };
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut cal: *mut xmlChar = 0 as *mut xmlChar;
    if path.is_null() {
        return 0 as *mut xmlChar;
    }
    uri = xmlParseURI(path as *const std::ffi::c_char);
    if !uri.is_null() {
        xmlFreeURI(uri);
        return xmlStrdup(path);
    }
    cal = xmlCanonicPath(path);
    if cal.is_null() {
        return 0 as *mut xmlChar;
    }
    memset(
        &mut temp as *mut xmlURI as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlURI>() as size_t,
    );
    temp.path = cal as *mut std::ffi::c_char;
    ret = xmlSaveUri(&mut temp);
    xmlFree.expect("non-null function pointer")(cal as *mut std::ffi::c_void);
    return ret;
}
