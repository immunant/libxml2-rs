use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:12"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:12"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:35"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:35"]
pub mod tree_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "489:8"]
    pub struct _xmlNode {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub ns: *mut xmlNs,
        pub content: *mut xmlChar,
        pub properties: *mut _xmlAttr,
        pub nsDef: *mut xmlNs,
        pub psvi: *mut std::ffi::c_void,
        pub line: std::ffi::c_ushort,
        pub extra: std::ffi::c_ushort,
    }
    #[c2rust::src_loc = "387:1"]
    pub type xmlNs = _xmlNs;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "389:8"]
    pub struct _xmlNs {
        pub next: *mut _xmlNs,
        pub type_0: xmlNsType,
        pub href: *const xmlChar,
        pub prefix: *const xmlChar,
        pub _private: *mut std::ffi::c_void,
        pub context: *mut _xmlDoc,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "551:8"]
    pub struct _xmlDoc {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *mut std::ffi::c_char,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub compression: std::ffi::c_int,
        pub standalone: std::ffi::c_int,
        pub intSubset: *mut _xmlDtd,
        pub extSubset: *mut _xmlDtd,
        pub oldNs: *mut _xmlNs,
        pub version: *const xmlChar,
        pub encoding: *const xmlChar,
        pub ids: *mut std::ffi::c_void,
        pub refs: *mut std::ffi::c_void,
        pub URL: *const xmlChar,
        pub charset: std::ffi::c_int,
        pub dict: *mut _xmlDict,
        pub psvi: *mut std::ffi::c_void,
        pub parseFlags: std::ffi::c_int,
        pub properties: std::ffi::c_int,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "406:8"]
    pub struct _xmlDtd {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDoc,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub notations: *mut std::ffi::c_void,
        pub elements: *mut std::ffi::c_void,
        pub attributes: *mut std::ffi::c_void,
        pub entities: *mut std::ffi::c_void,
        pub ExternalID: *const xmlChar,
        pub SystemID: *const xmlChar,
        pub pentities: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "159:9"]
    pub type xmlElementType = std::ffi::c_uint;
    #[c2rust::src_loc = "181:5"]
    pub const XML_DOCB_DOCUMENT_NODE: xmlElementType = 21;
    #[c2rust::src_loc = "179:5"]
    pub const XML_XINCLUDE_END: xmlElementType = 20;
    #[c2rust::src_loc = "178:5"]
    pub const XML_XINCLUDE_START: xmlElementType = 19;
    #[c2rust::src_loc = "177:5"]
    pub const XML_NAMESPACE_DECL: xmlElementType = 18;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ENTITY_DECL: xmlElementType = 17;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ATTRIBUTE_DECL: xmlElementType = 16;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ELEMENT_DECL: xmlElementType = 15;
    #[c2rust::src_loc = "173:5"]
    pub const XML_DTD_NODE: xmlElementType = 14;
    #[c2rust::src_loc = "172:5"]
    pub const XML_HTML_DOCUMENT_NODE: xmlElementType = 13;
    #[c2rust::src_loc = "171:5"]
    pub const XML_NOTATION_NODE: xmlElementType = 12;
    #[c2rust::src_loc = "170:5"]
    pub const XML_DOCUMENT_FRAG_NODE: xmlElementType = 11;
    #[c2rust::src_loc = "169:5"]
    pub const XML_DOCUMENT_TYPE_NODE: xmlElementType = 10;
    #[c2rust::src_loc = "168:5"]
    pub const XML_DOCUMENT_NODE: xmlElementType = 9;
    #[c2rust::src_loc = "167:5"]
    pub const XML_COMMENT_NODE: xmlElementType = 8;
    #[c2rust::src_loc = "166:5"]
    pub const XML_PI_NODE: xmlElementType = 7;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ENTITY_NODE: xmlElementType = 6;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ENTITY_REF_NODE: xmlElementType = 5;
    #[c2rust::src_loc = "163:5"]
    pub const XML_CDATA_SECTION_NODE: xmlElementType = 4;
    #[c2rust::src_loc = "162:5"]
    pub const XML_TEXT_NODE: xmlElementType = 3;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ATTRIBUTE_NODE: xmlElementType = 2;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ELEMENT_NODE: xmlElementType = 1;
    #[c2rust::src_loc = "375:1"]
    pub type xmlNsType = xmlElementType;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "434:8"]
    pub struct _xmlAttr {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlAttr,
        pub prev: *mut _xmlAttr,
        pub doc: *mut _xmlDoc,
        pub ns: *mut xmlNs,
        pub atype: xmlAttributeType,
        pub psvi: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "206:9"]
    pub type xmlAttributeType = std::ffi::c_uint;
    #[c2rust::src_loc = "216:5"]
    pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
    #[c2rust::src_loc = "215:5"]
    pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
    #[c2rust::src_loc = "214:5"]
    pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
    #[c2rust::src_loc = "213:5"]
    pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
    #[c2rust::src_loc = "212:5"]
    pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
    #[c2rust::src_loc = "207:5"]
    pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
    #[c2rust::src_loc = "550:1"]
    pub type xmlDocPtr = *mut xmlDoc;
    #[c2rust::src_loc = "549:1"]
    pub type xmlDoc = _xmlDoc;
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    use super::dict_h::_xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "986:11"]
        pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "1038:11"]
        pub fn xmlGetNsProp(
            node: *const xmlNode,
            name: *const xmlChar,
            nameSpace: *const xmlChar,
        ) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:35"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xlink.h:35"]
pub mod xlink_h {
    #[c2rust::src_loc = "32:1"]
    pub type xlinkHRef = *mut xmlChar;
    #[c2rust::src_loc = "33:1"]
    pub type xlinkRole = *mut xmlChar;
    #[c2rust::src_loc = "34:1"]
    pub type xlinkTitle = *mut xmlChar;
    #[c2rust::src_loc = "36:9"]
    pub type xlinkType = std::ffi::c_uint;
    #[c2rust::src_loc = "40:5"]
    pub const XLINK_TYPE_EXTENDED_SET: xlinkType = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XLINK_TYPE_EXTENDED: xlinkType = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XLINK_TYPE_SIMPLE: xlinkType = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XLINK_TYPE_NONE: xlinkType = 0;
    #[c2rust::src_loc = "43:9"]
    pub type xlinkShow = std::ffi::c_uint;
    #[c2rust::src_loc = "47:5"]
    pub const XLINK_SHOW_REPLACE: xlinkShow = 3;
    #[c2rust::src_loc = "46:5"]
    pub const XLINK_SHOW_EMBED: xlinkShow = 2;
    #[c2rust::src_loc = "45:5"]
    pub const XLINK_SHOW_NEW: xlinkShow = 1;
    #[c2rust::src_loc = "44:5"]
    pub const XLINK_SHOW_NONE: xlinkShow = 0;
    #[c2rust::src_loc = "50:9"]
    pub type xlinkActuate = std::ffi::c_uint;
    #[c2rust::src_loc = "53:5"]
    pub const XLINK_ACTUATE_ONREQUEST: xlinkActuate = 2;
    #[c2rust::src_loc = "52:5"]
    pub const XLINK_ACTUATE_AUTO: xlinkActuate = 1;
    #[c2rust::src_loc = "51:5"]
    pub const XLINK_ACTUATE_NONE: xlinkActuate = 0;
    #[c2rust::src_loc = "64:1"]
    pub type xlinkNodeDetectFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlNodePtr) -> ()>;
    #[c2rust::src_loc = "81:1"]
    pub type xlinkSimpleLinkFunk = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            xmlNodePtr,
            xlinkHRef,
            xlinkRole,
            xlinkTitle,
        ) -> (),
    >;
    #[c2rust::src_loc = "106:1"]
    pub type xlinkExtendedLinkFunk = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            xmlNodePtr,
            std::ffi::c_int,
            *const xlinkHRef,
            *const xlinkRole,
            std::ffi::c_int,
            *const xlinkRole,
            *const xlinkRole,
            *mut xlinkShow,
            *mut xlinkActuate,
            std::ffi::c_int,
            *const xlinkTitle,
            *mut *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "134:1"]
    pub type xlinkExtendedLinkSetFunk = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            xmlNodePtr,
            std::ffi::c_int,
            *const xlinkHRef,
            *const xlinkRole,
            std::ffi::c_int,
            *const xlinkTitle,
            *mut *const xmlChar,
        ) -> (),
    >;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "152:8"]
    pub struct _xlinkHandler {
        pub simple: xlinkSimpleLinkFunk,
        pub extended: xlinkExtendedLinkFunk,
        pub set: xlinkExtendedLinkSetFunk,
    }
    #[c2rust::src_loc = "150:1"]
    pub type xlinkHandler = _xlinkHandler;
    #[c2rust::src_loc = "151:1"]
    pub type xlinkHandlerPtr = *mut xlinkHandler;
    use super::tree_h::xmlNodePtr;
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/usr/include/stdio.h:12"]
pub mod stdio_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:35"]
pub mod globals_h {
    use super::xmlmemory_h::xmlFreeFunc;
    extern "C" {
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:20"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
use self::dict_h::_xmlDict;
use self::globals_h::xmlFree;
use self::stdio_h::snprintf;
pub use self::tree_h::{
    _xmlAttr, _xmlDoc, _xmlDtd, _xmlNode, _xmlNs, xmlAttributeType, xmlDoc, xmlDocPtr,
    xmlElementType, xmlGetNsProp, xmlNode, xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType, xmlSearchNs,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START,
};
pub use self::xlink_h::{
    _xlinkHandler, xlinkActuate, xlinkExtendedLinkFunk, xlinkExtendedLinkSetFunk, xlinkHRef,
    xlinkHandler, xlinkHandlerPtr, xlinkNodeDetectFunc, xlinkRole, xlinkShow, xlinkSimpleLinkFunk,
    xlinkTitle, xlinkType, XLINK_ACTUATE_AUTO, XLINK_ACTUATE_NONE, XLINK_ACTUATE_ONREQUEST,
    XLINK_SHOW_EMBED, XLINK_SHOW_NEW, XLINK_SHOW_NONE, XLINK_SHOW_REPLACE, XLINK_TYPE_EXTENDED,
    XLINK_TYPE_EXTENDED_SET, XLINK_TYPE_NONE, XLINK_TYPE_SIMPLE,
};
pub use self::xmlmemory_h::xmlFreeFunc;
pub use self::xmlstring_h::{xmlChar, xmlStrEqual};
#[c2rust::src_loc = "42:9"]
pub const XLINK_NAMESPACE: [std::ffi::c_char; 40] = unsafe {
    *::core::mem::transmute::<&[u8; 40], &[std::ffi::c_char; 40]>(
        b"http://www.w3.org/1999/xlink/namespace/\0",
    )
};
#[c2rust::src_loc = "43:9"]
pub const XHTML_NAMESPACE: [std::ffi::c_char; 30] = unsafe {
    *::core::mem::transmute::<&[u8; 30], &[std::ffi::c_char; 30]>(
        b"http://www.w3.org/1999/xhtml/\0",
    )
};
#[c2rust::src_loc = "51:24"]
static mut xlinkDefaultHandler: xlinkHandlerPtr = NULL as xlinkHandlerPtr;
#[c2rust::src_loc = "52:28"]
static mut xlinkDefaultDetect: xlinkNodeDetectFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xlinkNodeDetectFunc>(NULL as libc::intptr_t)
};
#[no_mangle]
#[c2rust::src_loc = "61:1"]
pub unsafe extern "C" fn xlinkGetDefaultHandler() -> xlinkHandlerPtr {
    return xlinkDefaultHandler;
}
#[no_mangle]
#[c2rust::src_loc = "73:1"]
pub unsafe extern "C" fn xlinkSetDefaultHandler(mut handler: xlinkHandlerPtr) {
    xlinkDefaultHandler = handler;
}
#[no_mangle]
#[c2rust::src_loc = "85:1"]
pub unsafe extern "C" fn xlinkGetDefaultDetect() -> xlinkNodeDetectFunc {
    return xlinkDefaultDetect;
}
#[no_mangle]
#[c2rust::src_loc = "96:1"]
pub unsafe extern "C" fn xlinkSetDefaultDetect(mut func: xlinkNodeDetectFunc) {
    xlinkDefaultDetect = func;
}
#[no_mangle]
#[c2rust::src_loc = "122:1"]
pub unsafe extern "C" fn xlinkIsLink(mut doc: xmlDocPtr, mut node: xmlNodePtr) -> xlinkType {
    let mut type_0: *mut xmlChar = NULL as *mut xmlChar;
    let mut role: *mut xmlChar = NULL as *mut xmlChar;
    let mut ret: xlinkType = XLINK_TYPE_NONE;
    if node.is_null() {
        return XLINK_TYPE_NONE;
    }
    if doc.is_null() {
        doc = (*node).doc as xmlDocPtr;
    }
    if !(!doc.is_null()
        && (*doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
    {
        !((*node).ns).is_null()
            && xmlStrEqual(
                (*(*node).ns).href,
                XHTML_NAMESPACE.as_ptr() as *const xmlChar,
            ) != 0;
    }
    type_0 = xmlGetNsProp(
        node as *const xmlNode,
        b"type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        XLINK_NAMESPACE.as_ptr() as *const xmlChar,
    );
    if !type_0.is_null() {
        if xmlStrEqual(
            type_0,
            b"simple\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            ret = XLINK_TYPE_SIMPLE;
        } else if xmlStrEqual(
            type_0,
            b"extended\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            role = xmlGetNsProp(
                node as *const xmlNode,
                b"role\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                XLINK_NAMESPACE.as_ptr() as *const xmlChar,
            );
            if !role.is_null() {
                let mut xlink: xmlNsPtr = 0 as *mut xmlNs;
                xlink = xmlSearchNs(doc, node, XLINK_NAMESPACE.as_ptr() as *const xmlChar);
                if xlink.is_null() {
                    if xmlStrEqual(
                        role,
                        b"xlink:external-linkset\0" as *const u8 as *const std::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                    {
                        ret = XLINK_TYPE_EXTENDED_SET;
                    }
                } else {
                    let mut buf: [xmlChar; 200] = [0; 200];
                    snprintf(
                        buf.as_mut_ptr() as *mut std::ffi::c_char,
                        ::core::mem::size_of::<[xmlChar; 200]>() as size_t,
                        b"%s:external-linkset\0" as *const u8 as *const std::ffi::c_char,
                        (*xlink).prefix as *mut std::ffi::c_char,
                    );
                    buf[(::core::mem::size_of::<[xmlChar; 200]>() as usize).wrapping_sub(1 as usize)
                        as usize] = 0 as xmlChar;
                    if xmlStrEqual(role, buf.as_mut_ptr()) != 0 {
                        ret = XLINK_TYPE_EXTENDED_SET;
                    }
                }
            }
            ret = XLINK_TYPE_EXTENDED;
        }
    }
    if !type_0.is_null() {
        xmlFree.expect("non-null function pointer")(type_0 as *mut std::ffi::c_void);
    }
    if !role.is_null() {
        xmlFree.expect("non-null function pointer")(role as *mut std::ffi::c_void);
    }
    return ret;
}
