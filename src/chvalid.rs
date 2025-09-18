use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:15"]
pub mod chvalid_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "30:8"]
    pub struct _xmlChSRange {
        pub low: std::ffi::c_ushort,
        pub high: std::ffi::c_ushort,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlChSRange = _xmlChSRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "37:8"]
    pub struct _xmlChLRange {
        pub low: std::ffi::c_uint,
        pub high: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "35:1"]
    pub type xmlChLRange = _xmlChLRange;
    #[c2rust::src_loc = "36:1"]
    pub type xmlChLRangePtr = *mut xmlChLRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "44:8"]
    pub struct _xmlChRangeGroup {
        pub nbShortRange: std::ffi::c_int,
        pub nbLongRange: std::ffi::c_int,
        pub shortRange: *const xmlChSRange,
        pub longRange: *const xmlChLRange,
    }
    #[c2rust::src_loc = "42:1"]
    pub type xmlChRangeGroup = _xmlChRangeGroup;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:14"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChLRangePtr, xmlChRangeGroup,
    xmlChSRange,
};
#[no_mangle]
#[c2rust::src_loc = "25:21"]
pub static mut xmlIsPubidChar_tab: [std::ffi::c_uchar; 256] = [
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0x1 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
];
#[c2rust::src_loc = "49:26"]
static mut xmlIsBaseChar_srng: [xmlChSRange; 197] = [
    {
        let mut init = _xmlChSRange {
            low: 0x100 as std::ffi::c_ushort,
            high: 0x131 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x134 as std::ffi::c_ushort,
            high: 0x13e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x141 as std::ffi::c_ushort,
            high: 0x148 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x14a as std::ffi::c_ushort,
            high: 0x17e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x180 as std::ffi::c_ushort,
            high: 0x1c3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1cd as std::ffi::c_ushort,
            high: 0x1f0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1f4 as std::ffi::c_ushort,
            high: 0x1f5 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1fa as std::ffi::c_ushort,
            high: 0x217 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x250 as std::ffi::c_ushort,
            high: 0x2a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2bb as std::ffi::c_ushort,
            high: 0x2c1 as std::ffi::c_ushort,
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
            high: 0x3d6 as std::ffi::c_ushort,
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
            high: 0x3f3 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x401 as std::ffi::c_ushort,
            high: 0x40c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x40e as std::ffi::c_ushort,
            high: 0x44f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x451 as std::ffi::c_ushort,
            high: 0x45c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x45e as std::ffi::c_ushort,
            high: 0x481 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x490 as std::ffi::c_ushort,
            high: 0x4c4 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4c7 as std::ffi::c_ushort,
            high: 0x4c8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4cb as std::ffi::c_ushort,
            high: 0x4cc as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4d0 as std::ffi::c_ushort,
            high: 0x4eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x4ee as std::ffi::c_ushort,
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
            high: 0x586 as std::ffi::c_ushort,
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
            low: 0x671 as std::ffi::c_ushort,
            high: 0x6b7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6ba as std::ffi::c_ushort,
            high: 0x6be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6c0 as std::ffi::c_ushort,
            high: 0x6ce as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6d0 as std::ffi::c_ushort,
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
            low: 0x905 as std::ffi::c_ushort,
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
            high: 0xa8b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa8d as std::ffi::c_ushort,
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
            low: 0xae0 as std::ffi::c_ushort,
            high: 0xae0 as std::ffi::c_ushort,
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
            low: 0xb36 as std::ffi::c_ushort,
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
            low: 0xe01 as std::ffi::c_ushort,
            high: 0xe2e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe30 as std::ffi::c_ushort,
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
            high: 0xeae as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xeb0 as std::ffi::c_ushort,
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
            low: 0xf40 as std::ffi::c_ushort,
            high: 0xf47 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf49 as std::ffi::c_ushort,
            high: 0xf69 as std::ffi::c_ushort,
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
            high: 0x10f6 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1100 as std::ffi::c_ushort,
            high: 0x1100 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1102 as std::ffi::c_ushort,
            high: 0x1103 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1105 as std::ffi::c_ushort,
            high: 0x1107 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1109 as std::ffi::c_ushort,
            high: 0x1109 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x110b as std::ffi::c_ushort,
            high: 0x110c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x110e as std::ffi::c_ushort,
            high: 0x1112 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x113c as std::ffi::c_ushort,
            high: 0x113c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x113e as std::ffi::c_ushort,
            high: 0x113e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1140 as std::ffi::c_ushort,
            high: 0x1140 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x114c as std::ffi::c_ushort,
            high: 0x114c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x114e as std::ffi::c_ushort,
            high: 0x114e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1150 as std::ffi::c_ushort,
            high: 0x1150 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1154 as std::ffi::c_ushort,
            high: 0x1155 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1159 as std::ffi::c_ushort,
            high: 0x1159 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x115f as std::ffi::c_ushort,
            high: 0x1161 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1163 as std::ffi::c_ushort,
            high: 0x1163 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1165 as std::ffi::c_ushort,
            high: 0x1165 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1167 as std::ffi::c_ushort,
            high: 0x1167 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1169 as std::ffi::c_ushort,
            high: 0x1169 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x116d as std::ffi::c_ushort,
            high: 0x116e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1172 as std::ffi::c_ushort,
            high: 0x1173 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x1175 as std::ffi::c_ushort,
            high: 0x1175 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x119e as std::ffi::c_ushort,
            high: 0x119e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11a8 as std::ffi::c_ushort,
            high: 0x11a8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11ab as std::ffi::c_ushort,
            high: 0x11ab as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11ae as std::ffi::c_ushort,
            high: 0x11af as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11b7 as std::ffi::c_ushort,
            high: 0x11b8 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11ba as std::ffi::c_ushort,
            high: 0x11ba as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11bc as std::ffi::c_ushort,
            high: 0x11c2 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11eb as std::ffi::c_ushort,
            high: 0x11eb as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11f0 as std::ffi::c_ushort,
            high: 0x11f0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x11f9 as std::ffi::c_ushort,
            high: 0x11f9 as std::ffi::c_ushort,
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
            low: 0x2126 as std::ffi::c_ushort,
            high: 0x2126 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x212a as std::ffi::c_ushort,
            high: 0x212b as std::ffi::c_ushort,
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
            low: 0x2180 as std::ffi::c_ushort,
            high: 0x2182 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3041 as std::ffi::c_ushort,
            high: 0x3094 as std::ffi::c_ushort,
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
            low: 0x3105 as std::ffi::c_ushort,
            high: 0x312c as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xac00 as std::ffi::c_ushort,
            high: 0xd7a3 as std::ffi::c_ushort,
        };
        init
    },
];
#[no_mangle]
#[c2rust::src_loc = "99:23"]
pub static mut xmlIsBaseCharGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 197 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlIsBaseChar_srng.as_ptr(),
            longRange: 0 as *const xmlChLRange as xmlChLRangePtr as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "102:26"]
static mut xmlIsChar_srng: [xmlChSRange; 2] = [
    {
        let mut init = _xmlChSRange {
            low: 0x100 as std::ffi::c_ushort,
            high: 0xd7ff as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xe000 as std::ffi::c_ushort,
            high: 0xfffd as std::ffi::c_ushort,
        };
        init
    },
];
#[c2rust::src_loc = "104:26"]
static mut xmlIsChar_lrng: [xmlChLRange; 1] = [{
    let mut init = _xmlChLRange {
        low: 0x10000 as std::ffi::c_uint,
        high: 0x10ffff as std::ffi::c_uint,
    };
    init
}];
#[no_mangle]
#[c2rust::src_loc = "105:23"]
pub static mut xmlIsCharGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 2 as std::ffi::c_int,
            nbLongRange: 1 as std::ffi::c_int,
            shortRange: xmlIsChar_srng.as_ptr(),
            longRange: xmlIsChar_lrng.as_ptr(),
        };
        init
    }
};
#[c2rust::src_loc = "108:26"]
static mut xmlIsCombining_srng: [xmlChSRange; 95] = [
    {
        let mut init = _xmlChSRange {
            low: 0x300 as std::ffi::c_ushort,
            high: 0x345 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x360 as std::ffi::c_ushort,
            high: 0x361 as std::ffi::c_ushort,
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
            low: 0x64b as std::ffi::c_ushort,
            high: 0x652 as std::ffi::c_ushort,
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
            low: 0x6dd as std::ffi::c_ushort,
            high: 0x6df as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x6e0 as std::ffi::c_ushort,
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
            high: 0x94c as std::ffi::c_ushort,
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
            high: 0x9be as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9bf as std::ffi::c_ushort,
            high: 0x9bf as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x9c0 as std::ffi::c_ushort,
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
            low: 0xa02 as std::ffi::c_ushort,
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
            low: 0xa3e as std::ffi::c_ushort,
            high: 0xa3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa3f as std::ffi::c_ushort,
            high: 0xa3f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xa40 as std::ffi::c_ushort,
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
            high: 0xb83 as std::ffi::c_ushort,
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
            high: 0xf3e as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf3f as std::ffi::c_ushort,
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
            high: 0xf8b as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf90 as std::ffi::c_ushort,
            high: 0xf95 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf97 as std::ffi::c_ushort,
            high: 0xf97 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xf99 as std::ffi::c_ushort,
            high: 0xfad as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb1 as std::ffi::c_ushort,
            high: 0xfb7 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0xfb9 as std::ffi::c_ushort,
            high: 0xfb9 as std::ffi::c_ushort,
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
            low: 0x302a as std::ffi::c_ushort,
            high: 0x302f as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x3099 as std::ffi::c_ushort,
            high: 0x3099 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x309a as std::ffi::c_ushort,
            high: 0x309a as std::ffi::c_ushort,
        };
        init
    },
];
#[no_mangle]
#[c2rust::src_loc = "133:23"]
pub static mut xmlIsCombiningGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 95 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlIsCombining_srng.as_ptr(),
            longRange: 0 as *const xmlChLRange as xmlChLRangePtr as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "136:26"]
static mut xmlIsDigit_srng: [xmlChSRange; 14] = [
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
];
#[no_mangle]
#[c2rust::src_loc = "141:23"]
pub static mut xmlIsDigitGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 14 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlIsDigit_srng.as_ptr(),
            longRange: 0 as *const xmlChLRange as xmlChLRangePtr as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "144:26"]
static mut xmlIsExtender_srng: [xmlChSRange; 10] = [
    {
        let mut init = _xmlChSRange {
            low: 0x2d0 as std::ffi::c_ushort,
            high: 0x2d0 as std::ffi::c_ushort,
        };
        init
    },
    {
        let mut init = _xmlChSRange {
            low: 0x2d1 as std::ffi::c_ushort,
            high: 0x2d1 as std::ffi::c_ushort,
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
            low: 0x640 as std::ffi::c_ushort,
            high: 0x640 as std::ffi::c_ushort,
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
];
#[no_mangle]
#[c2rust::src_loc = "148:23"]
pub static mut xmlIsExtenderGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 10 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlIsExtender_srng.as_ptr(),
            longRange: 0 as *const xmlChLRange as xmlChLRangePtr as *const xmlChLRange,
        };
        init
    }
};
#[c2rust::src_loc = "151:26"]
static mut xmlIsIdeographic_srng: [xmlChSRange; 3] = [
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
            low: 0x4e00 as std::ffi::c_ushort,
            high: 0x9fa5 as std::ffi::c_ushort,
        };
        init
    },
];
#[no_mangle]
#[c2rust::src_loc = "153:23"]
pub static mut xmlIsIdeographicGroup: xmlChRangeGroup = unsafe {
    {
        let mut init = _xmlChRangeGroup {
            nbShortRange: 3 as std::ffi::c_int,
            nbLongRange: 0 as std::ffi::c_int,
            shortRange: xmlIsIdeographic_srng.as_ptr(),
            longRange: 0 as *const xmlChLRange as xmlChLRangePtr as *const xmlChLRange,
        };
        init
    }
};
#[no_mangle]
#[c2rust::src_loc = "167:1"]
pub unsafe extern "C" fn xmlCharInRange(
    mut val: std::ffi::c_uint,
    mut rptr: *const xmlChRangeGroup,
) -> std::ffi::c_int {
    let mut low: std::ffi::c_int = 0;
    let mut high: std::ffi::c_int = 0;
    let mut mid: std::ffi::c_int = 0;
    let mut sptr: *const xmlChSRange = 0 as *const xmlChSRange;
    let mut lptr: *const xmlChLRange = 0 as *const xmlChLRange;
    if rptr.is_null() {
        return 0 as std::ffi::c_int;
    }
    if val < 0x10000 as std::ffi::c_uint {
        if (*rptr).nbShortRange == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        low = 0 as std::ffi::c_int;
        high = (*rptr).nbShortRange - 1 as std::ffi::c_int;
        sptr = (*rptr).shortRange;
        while low <= high {
            mid = (low + high) / 2 as std::ffi::c_int;
            if (val as std::ffi::c_ushort as std::ffi::c_int)
                < (*sptr.offset(mid as isize)).low as std::ffi::c_int
            {
                high = mid - 1 as std::ffi::c_int;
            } else if val as std::ffi::c_ushort as std::ffi::c_int
                > (*sptr.offset(mid as isize)).high as std::ffi::c_int
            {
                low = mid + 1 as std::ffi::c_int;
            } else {
                return 1 as std::ffi::c_int;
            }
        }
    } else {
        if (*rptr).nbLongRange == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        low = 0 as std::ffi::c_int;
        high = (*rptr).nbLongRange - 1 as std::ffi::c_int;
        lptr = (*rptr).longRange;
        while low <= high {
            mid = (low + high) / 2 as std::ffi::c_int;
            if val < (*lptr.offset(mid as isize)).low {
                high = mid - 1 as std::ffi::c_int;
            } else if val > (*lptr.offset(mid as isize)).high {
                low = mid + 1 as std::ffi::c_int;
            } else {
                return 1 as std::ffi::c_int;
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "225:1"]
pub unsafe extern "C" fn xmlIsBaseChar(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        (0x41 as std::ffi::c_uint <= ch && ch <= 0x5a as std::ffi::c_uint
            || 0x61 as std::ffi::c_uint <= ch && ch <= 0x7a as std::ffi::c_uint
            || 0xc0 as std::ffi::c_uint <= ch && ch <= 0xd6 as std::ffi::c_uint
            || 0xd8 as std::ffi::c_uint <= ch && ch <= 0xf6 as std::ffi::c_uint
            || 0xf8 as std::ffi::c_uint <= ch) as std::ffi::c_int
    } else {
        xmlCharInRange(ch, &xmlIsBaseCharGroup)
    };
}
#[no_mangle]
#[c2rust::src_loc = "240:1"]
pub unsafe extern "C" fn xmlIsBlank(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        (ch == 0x20 as std::ffi::c_uint
            || 0x9 as std::ffi::c_uint <= ch && ch <= 0xa as std::ffi::c_uint
            || ch == 0xd as std::ffi::c_uint) as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
}
#[no_mangle]
#[c2rust::src_loc = "255:1"]
pub unsafe extern "C" fn xmlIsChar(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        (0x9 as std::ffi::c_uint <= ch && ch <= 0xa as std::ffi::c_uint
            || ch == 0xd as std::ffi::c_uint
            || 0x20 as std::ffi::c_uint <= ch) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_uint <= ch && ch <= 0xd7ff as std::ffi::c_uint
            || 0xe000 as std::ffi::c_uint <= ch && ch <= 0xfffd as std::ffi::c_uint
            || 0x10000 as std::ffi::c_uint <= ch && ch <= 0x10ffff as std::ffi::c_uint)
            as std::ffi::c_int
    };
}
#[no_mangle]
#[c2rust::src_loc = "270:1"]
pub unsafe extern "C" fn xmlIsCombining(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        0 as std::ffi::c_int
    } else {
        xmlCharInRange(ch, &xmlIsCombiningGroup)
    };
}
#[no_mangle]
#[c2rust::src_loc = "285:1"]
pub unsafe extern "C" fn xmlIsDigit(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        (0x30 as std::ffi::c_uint <= ch && ch <= 0x39 as std::ffi::c_uint) as std::ffi::c_int
    } else {
        xmlCharInRange(ch, &xmlIsDigitGroup)
    };
}
#[no_mangle]
#[c2rust::src_loc = "300:1"]
pub unsafe extern "C" fn xmlIsExtender(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        (ch == 0xb7 as std::ffi::c_uint) as std::ffi::c_int
    } else {
        xmlCharInRange(ch, &xmlIsExtenderGroup)
    };
}
#[no_mangle]
#[c2rust::src_loc = "315:1"]
pub unsafe extern "C" fn xmlIsIdeographic(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        0 as std::ffi::c_int
    } else {
        (0x4e00 as std::ffi::c_uint <= ch && ch <= 0x9fa5 as std::ffi::c_uint
            || ch == 0x3007 as std::ffi::c_uint
            || 0x3021 as std::ffi::c_uint <= ch && ch <= 0x3029 as std::ffi::c_uint)
            as std::ffi::c_int
    };
}
#[no_mangle]
#[c2rust::src_loc = "330:1"]
pub unsafe extern "C" fn xmlIsPubidChar(mut ch: std::ffi::c_uint) -> std::ffi::c_int {
    return if ch < 0x100 as std::ffi::c_uint {
        xmlIsPubidChar_tab[ch as usize] as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
}
