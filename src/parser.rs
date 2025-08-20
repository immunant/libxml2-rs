use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:39"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "48:11"]
        pub fn xmlCharStrdup(cur: *const std::ffi::c_char) -> *mut xmlChar;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlStrcasestr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "66:11"]
        pub fn xmlStrncmp(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlStrcasecmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:39"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:51"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:52"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "129:11"]
        pub fn xmlInitMemory() -> std::ffi::c_int;
        #[c2rust::src_loc = "135:11"]
        pub fn xmlCleanupMemory();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:52"]
pub mod xmlIO_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "125:8"]
    pub struct _xmlParserInputBuffer {
        pub context: *mut std::ffi::c_void,
        pub readcallback: xmlInputReadCallback,
        pub closecallback: xmlInputCloseCallback,
        pub encoder: xmlCharEncodingHandlerPtr,
        pub buffer: xmlBufPtr,
        pub raw: xmlBufPtr,
        pub compressed: std::ffi::c_int,
        pub error: std::ffi::c_int,
        pub rawconsumed: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "63:1"]
    pub type xmlInputCloseCallback =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "54:1"]
    pub type xmlInputReadCallback = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *mut std::ffi::c_char,
            std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandlerPtr, XML_CHAR_ENCODING_NONE};
    use super::tree_h::{xmlBufPtr, xmlParserInputBuffer, xmlParserInputBufferPtr};
    extern "C" {
        #[c2rust::src_loc = "158:11"]
        pub fn xmlCleanupInputCallbacks();
        #[c2rust::src_loc = "164:11"]
        pub fn xmlRegisterDefaultInputCallbacks();
        #[c2rust::src_loc = "166:11"]
        pub fn xmlAllocParserInputBuffer(enc: xmlCharEncoding) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "175:11"]
        pub fn xmlParserInputBufferCreateFd(
            fd: std::ffi::c_int,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "178:11"]
        pub fn xmlParserInputBufferCreateMem(
            mem: *const std::ffi::c_char,
            size: std::ffi::c_int,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "184:11"]
        pub fn xmlParserInputBufferCreateIO(
            ioread: xmlInputReadCallback,
            ioclose: xmlInputCloseCallback,
            ioctx: *mut std::ffi::c_void,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "195:11"]
        pub fn xmlParserInputBufferPush(
            in_0: xmlParserInputBufferPtr,
            len: std::ffi::c_int,
            buf: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "199:11"]
        pub fn xmlFreeParserInputBuffer(in_0: xmlParserInputBufferPtr);
        #[c2rust::src_loc = "201:11"]
        pub fn xmlParserGetDirectory(filename: *const std::ffi::c_char) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "218:11"]
        pub fn xmlCleanupOutputCallbacks();
        #[c2rust::src_loc = "220:11"]
        pub fn xmlRegisterDefaultOutputCallbacks();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:52"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    #[c2rust::src_loc = "35:1"]
    pub type xmlParserInput = _xmlParserInput;
    #[c2rust::src_loc = "36:1"]
    pub type xmlParserInputPtr = *mut xmlParserInput;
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
    #[c2rust::src_loc = "433:1"]
    pub type xmlAttrPtr = *mut xmlAttr;
    #[c2rust::src_loc = "432:1"]
    pub type xmlAttr = _xmlAttr;
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
    #[c2rust::src_loc = "550:1"]
    pub type xmlDocPtr = *mut xmlDoc;
    #[c2rust::src_loc = "549:1"]
    pub type xmlDoc = _xmlDoc;
    #[c2rust::src_loc = "49:1"]
    pub type xmlEntityPtr = *mut xmlEntity;
    #[c2rust::src_loc = "48:1"]
    pub type xmlEntity = _xmlEntity;
    #[c2rust::src_loc = "42:1"]
    pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
    #[c2rust::src_loc = "41:1"]
    pub type xmlSAXLocator = _xmlSAXLocator;
    #[c2rust::src_loc = "305:1"]
    pub type xmlElementContentPtr = *mut xmlElementContent;
    #[c2rust::src_loc = "304:1"]
    pub type xmlElementContent = _xmlElementContent;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "306:8"]
    pub struct _xmlElementContent {
        pub type_0: xmlElementContentType,
        pub ocur: xmlElementContentOccur,
        pub name: *const xmlChar,
        pub c1: *mut _xmlElementContent,
        pub c2: *mut _xmlElementContent,
        pub parent: *mut _xmlElementContent,
        pub prefix: *const xmlChar,
    }
    #[c2rust::src_loc = "290:9"]
    pub type xmlElementContentOccur = std::ffi::c_uint;
    #[c2rust::src_loc = "294:5"]
    pub const XML_ELEMENT_CONTENT_PLUS: xmlElementContentOccur = 4;
    #[c2rust::src_loc = "293:5"]
    pub const XML_ELEMENT_CONTENT_MULT: xmlElementContentOccur = 3;
    #[c2rust::src_loc = "292:5"]
    pub const XML_ELEMENT_CONTENT_OPT: xmlElementContentOccur = 2;
    #[c2rust::src_loc = "291:5"]
    pub const XML_ELEMENT_CONTENT_ONCE: xmlElementContentOccur = 1;
    #[c2rust::src_loc = "278:9"]
    pub type xmlElementContentType = std::ffi::c_uint;
    #[c2rust::src_loc = "282:5"]
    pub const XML_ELEMENT_CONTENT_OR: xmlElementContentType = 4;
    #[c2rust::src_loc = "281:5"]
    pub const XML_ELEMENT_CONTENT_SEQ: xmlElementContentType = 3;
    #[c2rust::src_loc = "280:5"]
    pub const XML_ELEMENT_CONTENT_ELEMENT: xmlElementContentType = 2;
    #[c2rust::src_loc = "279:5"]
    pub const XML_ELEMENT_CONTENT_PCDATA: xmlElementContentType = 1;
    #[c2rust::src_loc = "239:1"]
    pub type xmlEnumerationPtr = *mut xmlEnumeration;
    #[c2rust::src_loc = "238:1"]
    pub type xmlEnumeration = _xmlEnumeration;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "240:8"]
    pub struct _xmlEnumeration {
        pub next: *mut _xmlEnumeration,
        pub name: *const xmlChar,
    }
    #[c2rust::src_loc = "38:1"]
    pub type xmlParserCtxt = _xmlParserCtxt;
    #[c2rust::src_loc = "39:1"]
    pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
    #[c2rust::src_loc = "44:1"]
    pub type xmlSAXHandler = _xmlSAXHandler;
    #[c2rust::src_loc = "45:1"]
    pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
    #[c2rust::src_loc = "74:9"]
    pub type xmlBufferAllocationScheme = std::ffi::c_uint;
    #[c2rust::src_loc = "80:5"]
    pub const XML_BUFFER_ALLOC_BOUNDED: xmlBufferAllocationScheme = 5;
    #[c2rust::src_loc = "79:5"]
    pub const XML_BUFFER_ALLOC_HYBRID: xmlBufferAllocationScheme = 4;
    #[c2rust::src_loc = "78:5"]
    pub const XML_BUFFER_ALLOC_IO: xmlBufferAllocationScheme = 3;
    #[c2rust::src_loc = "77:5"]
    pub const XML_BUFFER_ALLOC_IMMUTABLE: xmlBufferAllocationScheme = 2;
    #[c2rust::src_loc = "76:5"]
    pub const XML_BUFFER_ALLOC_EXACT: xmlBufferAllocationScheme = 1;
    #[c2rust::src_loc = "75:5"]
    pub const XML_BUFFER_ALLOC_DOUBLEIT: xmlBufferAllocationScheme = 0;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "91:8"]
    pub struct _xmlBuffer {
        pub content: *mut xmlChar,
        pub use_0: std::ffi::c_uint,
        pub size: std::ffi::c_uint,
        pub alloc: xmlBufferAllocationScheme,
        pub contentIO: *mut xmlChar,
    }
    #[c2rust::src_loc = "89:1"]
    pub type xmlBuffer = _xmlBuffer;
    #[c2rust::src_loc = "90:1"]
    pub type xmlBufferPtr = *mut xmlBuffer;
    #[c2rust::src_loc = "225:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "229:5"]
    pub const XML_ATTRIBUTE_FIXED: C2RustUnnamed = 4;
    #[c2rust::src_loc = "228:5"]
    pub const XML_ATTRIBUTE_IMPLIED: C2RustUnnamed = 3;
    #[c2rust::src_loc = "227:5"]
    pub const XML_ATTRIBUTE_REQUIRED: C2RustUnnamed = 2;
    #[c2rust::src_loc = "226:5"]
    pub const XML_ATTRIBUTE_NONE: C2RustUnnamed = 1;
    #[c2rust::src_loc = "322:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "327:5"]
    pub const XML_ELEMENT_TYPE_ELEMENT: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "326:5"]
    pub const XML_ELEMENT_TYPE_MIXED: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "325:5"]
    pub const XML_ELEMENT_TYPE_ANY: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "324:5"]
    pub const XML_ELEMENT_TYPE_EMPTY: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "323:5"]
    pub const XML_ELEMENT_TYPE_UNDEFINED: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    #[c2rust::src_loc = "532:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "541:5"]
    pub const XML_DOC_HTML: C2RustUnnamed_1 = 128;
    #[c2rust::src_loc = "540:5"]
    pub const XML_DOC_INTERNAL: C2RustUnnamed_1 = 64;
    #[c2rust::src_loc = "538:5"]
    pub const XML_DOC_USERBUILT: C2RustUnnamed_1 = 32;
    #[c2rust::src_loc = "537:5"]
    pub const XML_DOC_XINCLUDE: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "536:5"]
    pub const XML_DOC_DTDVALID: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "535:5"]
    pub const XML_DOC_OLD10: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "534:5"]
    pub const XML_DOC_NSVALID: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "533:5"]
    pub const XML_DOC_WELLFORMED: C2RustUnnamed_1 = 1;
    use super::__stddef_size_t_h::size_t;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXHandler, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "120:11"]
        pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar;
        #[c2rust::src_loc = "122:11"]
        pub fn xmlBufUse(buf: xmlBufPtr) -> size_t;
        #[c2rust::src_loc = "680:11"]
        pub fn xmlBuildQName(
            ncname: *const xmlChar,
            prefix: *const xmlChar,
            memory: *mut xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "688:11"]
        pub fn xmlSplitQName3(name: *const xmlChar, len: *mut std::ffi::c_int) -> *const xmlChar;
        #[c2rust::src_loc = "701:11"]
        pub fn xmlBufferCreate() -> xmlBufferPtr;
        #[c2rust::src_loc = "711:11"]
        pub fn xmlBufferFree(buf: xmlBufferPtr);
        #[c2rust::src_loc = "716:11"]
        pub fn xmlBufferAdd(
            buf: xmlBufferPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "751:11"]
        pub fn xmlCreateIntSubset(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "756:11"]
        pub fn xmlNewDtd(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "779:11"]
        pub fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "871:11"]
        pub fn xmlNewComment(content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "886:11"]
        pub fn xmlDocCopyNode(
            node: xmlNodePtr,
            doc: xmlDocPtr,
            recursive: std::ffi::c_int,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "921:11"]
        pub fn xmlGetLastChild(parent: *const xmlNode) -> xmlNodePtr;
        #[c2rust::src_loc = "923:11"]
        pub fn xmlNodeIsText(node: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "941:11"]
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "944:11"]
        pub fn xmlAddChildList(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "973:11"]
        pub fn xmlFreeNodeList(cur: xmlNodePtr);
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "977:11"]
        pub fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr);
        #[c2rust::src_loc = "990:11"]
        pub fn xmlSearchNsByHref(
            doc: xmlDocPtr,
            node: xmlNodePtr,
            href: *const xmlChar,
        ) -> xmlNsPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:52"]
pub mod encoding_h {
    #[c2rust::src_loc = "145:1"]
    pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
    #[c2rust::src_loc = "144:1"]
    pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "146:8"]
    pub struct _xmlCharEncodingHandler {
        pub name: *mut std::ffi::c_char,
        pub input: xmlCharEncodingInputFunc,
        pub output: xmlCharEncodingOutputFunc,
        pub iconv_in: iconv_t,
        pub iconv_out: iconv_t,
    }
    #[c2rust::src_loc = "123:1"]
    pub type xmlCharEncodingOutputFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_uchar,
            *mut std::ffi::c_int,
            *const std::ffi::c_uchar,
            *mut std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "101:1"]
    pub type xmlCharEncodingInputFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_uchar,
            *mut std::ffi::c_int,
            *const std::ffi::c_uchar,
            *mut std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "58:9"]
    pub type xmlCharEncoding = std::ffi::c_int;
    #[c2rust::src_loc = "82:5"]
    pub const XML_CHAR_ENCODING_ASCII: xmlCharEncoding = 22;
    #[c2rust::src_loc = "81:5"]
    pub const XML_CHAR_ENCODING_EUC_JP: xmlCharEncoding = 21;
    #[c2rust::src_loc = "80:5"]
    pub const XML_CHAR_ENCODING_SHIFT_JIS: xmlCharEncoding = 20;
    #[c2rust::src_loc = "79:5"]
    pub const XML_CHAR_ENCODING_2022_JP: xmlCharEncoding = 19;
    #[c2rust::src_loc = "78:5"]
    pub const XML_CHAR_ENCODING_8859_9: xmlCharEncoding = 18;
    #[c2rust::src_loc = "77:5"]
    pub const XML_CHAR_ENCODING_8859_8: xmlCharEncoding = 17;
    #[c2rust::src_loc = "76:5"]
    pub const XML_CHAR_ENCODING_8859_7: xmlCharEncoding = 16;
    #[c2rust::src_loc = "75:5"]
    pub const XML_CHAR_ENCODING_8859_6: xmlCharEncoding = 15;
    #[c2rust::src_loc = "74:5"]
    pub const XML_CHAR_ENCODING_8859_5: xmlCharEncoding = 14;
    #[c2rust::src_loc = "73:5"]
    pub const XML_CHAR_ENCODING_8859_4: xmlCharEncoding = 13;
    #[c2rust::src_loc = "72:5"]
    pub const XML_CHAR_ENCODING_8859_3: xmlCharEncoding = 12;
    #[c2rust::src_loc = "71:5"]
    pub const XML_CHAR_ENCODING_8859_2: xmlCharEncoding = 11;
    #[c2rust::src_loc = "70:5"]
    pub const XML_CHAR_ENCODING_8859_1: xmlCharEncoding = 10;
    #[c2rust::src_loc = "69:5"]
    pub const XML_CHAR_ENCODING_UCS2: xmlCharEncoding = 9;
    #[c2rust::src_loc = "68:5"]
    pub const XML_CHAR_ENCODING_UCS4_3412: xmlCharEncoding = 8;
    #[c2rust::src_loc = "67:5"]
    pub const XML_CHAR_ENCODING_UCS4_2143: xmlCharEncoding = 7;
    #[c2rust::src_loc = "66:5"]
    pub const XML_CHAR_ENCODING_EBCDIC: xmlCharEncoding = 6;
    #[c2rust::src_loc = "65:5"]
    pub const XML_CHAR_ENCODING_UCS4BE: xmlCharEncoding = 5;
    #[c2rust::src_loc = "64:5"]
    pub const XML_CHAR_ENCODING_UCS4LE: xmlCharEncoding = 4;
    #[c2rust::src_loc = "63:5"]
    pub const XML_CHAR_ENCODING_UTF16BE: xmlCharEncoding = 3;
    #[c2rust::src_loc = "62:5"]
    pub const XML_CHAR_ENCODING_UTF16LE: xmlCharEncoding = 2;
    #[c2rust::src_loc = "61:5"]
    pub const XML_CHAR_ENCODING_UTF8: xmlCharEncoding = 1;
    #[c2rust::src_loc = "60:5"]
    pub const XML_CHAR_ENCODING_NONE: xmlCharEncoding = 0;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CHAR_ENCODING_ERROR: xmlCharEncoding = -1;
    use super::iconv_h::iconv_t;
    extern "C" {
        #[c2rust::src_loc = "171:11"]
        pub fn xmlInitCharEncodingHandlers();
        #[c2rust::src_loc = "173:11"]
        pub fn xmlCleanupCharEncodingHandlers();
        #[c2rust::src_loc = "179:11"]
        pub fn xmlFindCharEncodingHandler(
            name: *const std::ffi::c_char,
        ) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "206:11"]
        pub fn xmlDetectCharEncoding(
            in_0: *const std::ffi::c_uchar,
            len: std::ffi::c_int,
        ) -> xmlCharEncoding;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:52"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:52"]
pub mod parser_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "54:8"]
    pub struct _xmlParserInput {
        pub buf: xmlParserInputBufferPtr,
        pub filename: *const std::ffi::c_char,
        pub directory: *const std::ffi::c_char,
        pub base: *const xmlChar,
        pub cur: *const xmlChar,
        pub end: *const xmlChar,
        pub length: std::ffi::c_int,
        pub line: std::ffi::c_int,
        pub col: std::ffi::c_int,
        pub consumed: std::ffi::c_ulong,
        pub free: xmlParserInputDeallocate,
        pub encoding: *const xmlChar,
        pub version: *const xmlChar,
        pub standalone: std::ffi::c_int,
        pub id: std::ffi::c_int,
    }
    #[c2rust::src_loc = "52:1"]
    pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "184:8"]
    pub struct _xmlParserCtxt {
        pub sax: *mut _xmlSAXHandler,
        pub userData: *mut std::ffi::c_void,
        pub myDoc: xmlDocPtr,
        pub wellFormed: std::ffi::c_int,
        pub replaceEntities: std::ffi::c_int,
        pub version: *const xmlChar,
        pub encoding: *const xmlChar,
        pub standalone: std::ffi::c_int,
        pub html: std::ffi::c_int,
        pub input: xmlParserInputPtr,
        pub inputNr: std::ffi::c_int,
        pub inputMax: std::ffi::c_int,
        pub inputTab: *mut xmlParserInputPtr,
        pub node: xmlNodePtr,
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
        pub record_info: std::ffi::c_int,
        pub node_seq: xmlParserNodeInfoSeq,
        pub errNo: std::ffi::c_int,
        pub hasExternalSubset: std::ffi::c_int,
        pub hasPErefs: std::ffi::c_int,
        pub external: std::ffi::c_int,
        pub valid: std::ffi::c_int,
        pub validate: std::ffi::c_int,
        pub vctxt: xmlValidCtxt,
        pub instate: xmlParserInputState,
        pub token: std::ffi::c_int,
        pub directory: *mut std::ffi::c_char,
        pub name: *const xmlChar,
        pub nameNr: std::ffi::c_int,
        pub nameMax: std::ffi::c_int,
        pub nameTab: *mut *const xmlChar,
        pub nbChars: std::ffi::c_long,
        pub checkIndex: std::ffi::c_long,
        pub keepBlanks: std::ffi::c_int,
        pub disableSAX: std::ffi::c_int,
        pub inSubset: std::ffi::c_int,
        pub intSubName: *const xmlChar,
        pub extSubURI: *mut xmlChar,
        pub extSubSystem: *mut xmlChar,
        pub space: *mut std::ffi::c_int,
        pub spaceNr: std::ffi::c_int,
        pub spaceMax: std::ffi::c_int,
        pub spaceTab: *mut std::ffi::c_int,
        pub depth: std::ffi::c_int,
        pub entity: xmlParserInputPtr,
        pub charset: std::ffi::c_int,
        pub nodelen: std::ffi::c_int,
        pub nodemem: std::ffi::c_int,
        pub pedantic: std::ffi::c_int,
        pub _private: *mut std::ffi::c_void,
        pub loadsubset: std::ffi::c_int,
        pub linenumbers: std::ffi::c_int,
        pub catalogs: *mut std::ffi::c_void,
        pub recovery: std::ffi::c_int,
        pub progressive: std::ffi::c_int,
        pub dict: xmlDictPtr,
        pub atts: *mut *const xmlChar,
        pub maxatts: std::ffi::c_int,
        pub docdict: std::ffi::c_int,
        pub str_xml: *const xmlChar,
        pub str_xmlns: *const xmlChar,
        pub str_xml_ns: *const xmlChar,
        pub sax2: std::ffi::c_int,
        pub nsNr: std::ffi::c_int,
        pub nsMax: std::ffi::c_int,
        pub nsTab: *mut *const xmlChar,
        pub attallocs: *mut std::ffi::c_int,
        pub pushTab: *mut *mut std::ffi::c_void,
        pub attsDefault: xmlHashTablePtr,
        pub attsSpecial: xmlHashTablePtr,
        pub nsWellFormed: std::ffi::c_int,
        pub options: std::ffi::c_int,
        pub dictNames: std::ffi::c_int,
        pub freeElemsNr: std::ffi::c_int,
        pub freeElems: xmlNodePtr,
        pub freeAttrsNr: std::ffi::c_int,
        pub freeAttrs: xmlAttrPtr,
        pub lastError: xmlError,
        pub parseMode: xmlParserMode,
        pub nbentities: std::ffi::c_ulong,
        pub sizeentities: std::ffi::c_ulong,
        pub nodeInfo: *mut xmlParserNodeInfo,
        pub nodeInfoNr: std::ffi::c_int,
        pub nodeInfoMax: std::ffi::c_int,
        pub nodeInfoTab: *mut xmlParserNodeInfo,
        pub input_id: std::ffi::c_int,
        pub sizeentcopy: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "86:1"]
    pub type xmlParserNodeInfo = _xmlParserNodeInfo;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "89:8"]
    pub struct _xmlParserNodeInfo {
        pub node: *const _xmlNode,
        pub begin_pos: std::ffi::c_ulong,
        pub begin_line: std::ffi::c_ulong,
        pub end_pos: std::ffi::c_ulong,
        pub end_line: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "163:9"]
    pub type xmlParserMode = std::ffi::c_uint;
    #[c2rust::src_loc = "169:5"]
    pub const XML_PARSE_READER: xmlParserMode = 5;
    #[c2rust::src_loc = "168:5"]
    pub const XML_PARSE_PUSH_SAX: xmlParserMode = 4;
    #[c2rust::src_loc = "167:5"]
    pub const XML_PARSE_PUSH_DOM: xmlParserMode = 3;
    #[c2rust::src_loc = "166:5"]
    pub const XML_PARSE_SAX: xmlParserMode = 2;
    #[c2rust::src_loc = "165:5"]
    pub const XML_PARSE_DOM: xmlParserMode = 1;
    #[c2rust::src_loc = "164:5"]
    pub const XML_PARSE_UNKNOWN: xmlParserMode = 0;
    #[c2rust::src_loc = "112:9"]
    pub type xmlParserInputState = std::ffi::c_int;
    #[c2rust::src_loc = "130:5"]
    pub const XML_PARSER_PUBLIC_LITERAL: xmlParserInputState = 16;
    #[c2rust::src_loc = "129:5"]
    pub const XML_PARSER_IGNORE: xmlParserInputState = 15;
    #[c2rust::src_loc = "128:5"]
    pub const XML_PARSER_EPILOG: xmlParserInputState = 14;
    #[c2rust::src_loc = "127:5"]
    pub const XML_PARSER_SYSTEM_LITERAL: xmlParserInputState = 13;
    #[c2rust::src_loc = "126:5"]
    pub const XML_PARSER_ATTRIBUTE_VALUE: xmlParserInputState = 12;
    #[c2rust::src_loc = "125:5"]
    pub const XML_PARSER_ENTITY_VALUE: xmlParserInputState = 11;
    #[c2rust::src_loc = "124:5"]
    pub const XML_PARSER_ENTITY_DECL: xmlParserInputState = 10;
    #[c2rust::src_loc = "123:5"]
    pub const XML_PARSER_END_TAG: xmlParserInputState = 9;
    #[c2rust::src_loc = "122:5"]
    pub const XML_PARSER_CDATA_SECTION: xmlParserInputState = 8;
    #[c2rust::src_loc = "121:5"]
    pub const XML_PARSER_CONTENT: xmlParserInputState = 7;
    #[c2rust::src_loc = "120:5"]
    pub const XML_PARSER_START_TAG: xmlParserInputState = 6;
    #[c2rust::src_loc = "119:5"]
    pub const XML_PARSER_COMMENT: xmlParserInputState = 5;
    #[c2rust::src_loc = "118:5"]
    pub const XML_PARSER_PROLOG: xmlParserInputState = 4;
    #[c2rust::src_loc = "117:5"]
    pub const XML_PARSER_DTD: xmlParserInputState = 3;
    #[c2rust::src_loc = "116:5"]
    pub const XML_PARSER_PI: xmlParserInputState = 2;
    #[c2rust::src_loc = "115:5"]
    pub const XML_PARSER_MISC: xmlParserInputState = 1;
    #[c2rust::src_loc = "114:5"]
    pub const XML_PARSER_START: xmlParserInputState = 0;
    #[c2rust::src_loc = "113:5"]
    pub const XML_PARSER_EOF: xmlParserInputState = -1;
    #[c2rust::src_loc = "98:1"]
    pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "100:8"]
    pub struct _xmlParserNodeInfoSeq {
        pub maximum: std::ffi::c_ulong,
        pub length: std::ffi::c_ulong,
        pub buffer: *mut xmlParserNodeInfo,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "719:8"]
    pub struct _xmlSAXHandler {
        pub internalSubset: internalSubsetSAXFunc,
        pub isStandalone: isStandaloneSAXFunc,
        pub hasInternalSubset: hasInternalSubsetSAXFunc,
        pub hasExternalSubset: hasExternalSubsetSAXFunc,
        pub resolveEntity: resolveEntitySAXFunc,
        pub getEntity: getEntitySAXFunc,
        pub entityDecl: entityDeclSAXFunc,
        pub notationDecl: notationDeclSAXFunc,
        pub attributeDecl: attributeDeclSAXFunc,
        pub elementDecl: elementDeclSAXFunc,
        pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
        pub setDocumentLocator: setDocumentLocatorSAXFunc,
        pub startDocument: startDocumentSAXFunc,
        pub endDocument: endDocumentSAXFunc,
        pub startElement: startElementSAXFunc,
        pub endElement: endElementSAXFunc,
        pub reference: referenceSAXFunc,
        pub characters: charactersSAXFunc,
        pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
        pub processingInstruction: processingInstructionSAXFunc,
        pub comment: commentSAXFunc,
        pub warning: warningSAXFunc,
        pub error: errorSAXFunc,
        pub fatalError: fatalErrorSAXFunc,
        pub getParameterEntity: getParameterEntitySAXFunc,
        pub cdataBlock: cdataBlockSAXFunc,
        pub externalSubset: externalSubsetSAXFunc,
        pub initialized: std::ffi::c_uint,
        pub _private: *mut std::ffi::c_void,
        pub startElementNs: startElementNsSAX2Func,
        pub endElementNs: endElementNsSAX2Func,
        pub serror: xmlStructuredErrorFunc,
    }
    #[c2rust::src_loc = "713:1"]
    pub type endElementNsSAX2Func = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "692:1"]
    pub type startElementNsSAX2Func = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
            std::ffi::c_int,
            *mut *const xmlChar,
            std::ffi::c_int,
            std::ffi::c_int,
            *mut *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "375:1"]
    pub type externalSubsetSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "596:1"]
    pub type cdataBlockSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "399:1"]
    pub type getParameterEntitySAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr>;
    #[c2rust::src_loc = "630:1"]
    pub type fatalErrorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "618:1"]
    pub type errorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "608:1"]
    pub type warningSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "586:1"]
    pub type commentSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "576:1"]
    pub type processingInstructionSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "565:1"]
    pub type ignorableWhitespaceSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "553:1"]
    pub type charactersSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "543:1"]
    pub type referenceSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "520:1"]
    pub type endElementSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "510:1"]
    pub type startElementSAXFunc = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *mut *const xmlChar) -> (),
    >;
    #[c2rust::src_loc = "501:1"]
    pub type endDocumentSAXFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "494:1"]
    pub type startDocumentSAXFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "486:1"]
    pub type setDocumentLocatorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "321:8"]
    pub struct _xmlSAXLocator {
        pub getPublicId: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>,
        pub getSystemId: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>,
        pub getLineNumber: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>,
        pub getColumnNumber: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>,
    }
    #[c2rust::src_loc = "473:1"]
    pub type unparsedEntityDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "459:1"]
    pub type elementDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            std::ffi::c_int,
            xmlElementContentPtr,
        ) -> (),
    >;
    #[c2rust::src_loc = "443:1"]
    pub type attributeDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            std::ffi::c_int,
            std::ffi::c_int,
            *const xmlChar,
            xmlEnumerationPtr,
        ) -> (),
    >;
    #[c2rust::src_loc = "427:1"]
    pub type notationDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "412:1"]
    pub type entityDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            std::ffi::c_int,
            *const xmlChar,
            *const xmlChar,
            *mut xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "388:1"]
    pub type getEntitySAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr>;
    #[c2rust::src_loc = "350:1"]
    pub type resolveEntitySAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlParserInputPtr,
    >;
    #[c2rust::src_loc = "659:1"]
    pub type hasExternalSubsetSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "649:1"]
    pub type hasInternalSubsetSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "640:1"]
    pub type isStandaloneSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "362:1"]
    pub type internalSubsetSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "87:1"]
    pub type xmlParserNodeInfoPtr = *mut xmlParserNodeInfo;
    #[c2rust::src_loc = "99:1"]
    pub type xmlParserNodeInfoSeqPtr = *mut xmlParserNodeInfoSeq;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "760:8"]
    pub struct _xmlSAXHandlerV1 {
        pub internalSubset: internalSubsetSAXFunc,
        pub isStandalone: isStandaloneSAXFunc,
        pub hasInternalSubset: hasInternalSubsetSAXFunc,
        pub hasExternalSubset: hasExternalSubsetSAXFunc,
        pub resolveEntity: resolveEntitySAXFunc,
        pub getEntity: getEntitySAXFunc,
        pub entityDecl: entityDeclSAXFunc,
        pub notationDecl: notationDeclSAXFunc,
        pub attributeDecl: attributeDeclSAXFunc,
        pub elementDecl: elementDeclSAXFunc,
        pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
        pub setDocumentLocator: setDocumentLocatorSAXFunc,
        pub startDocument: startDocumentSAXFunc,
        pub endDocument: endDocumentSAXFunc,
        pub startElement: startElementSAXFunc,
        pub endElement: endElementSAXFunc,
        pub reference: referenceSAXFunc,
        pub characters: charactersSAXFunc,
        pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
        pub processingInstruction: processingInstructionSAXFunc,
        pub comment: commentSAXFunc,
        pub warning: warningSAXFunc,
        pub error: errorSAXFunc,
        pub fatalError: fatalErrorSAXFunc,
        pub getParameterEntity: getParameterEntitySAXFunc,
        pub cdataBlock: cdataBlockSAXFunc,
        pub externalSubset: externalSubsetSAXFunc,
        pub initialized: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "758:1"]
    pub type xmlSAXHandlerV1 = _xmlSAXHandlerV1;
    #[c2rust::src_loc = "1109:5"]
    pub const XML_PARSE_OLD10: C2RustUnnamed_3 = 131072;
    #[c2rust::src_loc = "1111:5"]
    pub const XML_PARSE_HUGE: C2RustUnnamed_3 = 524288;
    #[c2rust::src_loc = "1113:5"]
    pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_3 = 2097152;
    #[c2rust::src_loc = "1093:5"]
    pub const XML_PARSE_DTDATTR: C2RustUnnamed_3 = 8;
    #[c2rust::src_loc = "1092:5"]
    pub const XML_PARSE_DTDLOAD: C2RustUnnamed_3 = 4;
    #[c2rust::src_loc = "1094:5"]
    pub const XML_PARSE_DTDVALID: C2RustUnnamed_3 = 16;
    #[c2rust::src_loc = "1091:5"]
    pub const XML_PARSE_NOENT: C2RustUnnamed_3 = 2;
    #[c2rust::src_loc = "1112:5"]
    pub const XML_PARSE_OLDSAX: C2RustUnnamed_3 = 1048576;
    #[c2rust::src_loc = "1103:5"]
    pub const XML_PARSE_NSCLEAN: C2RustUnnamed_3 = 8192;
    #[c2rust::src_loc = "1114:5"]
    pub const XML_PARSE_BIG_LINES: C2RustUnnamed_3 = 4194304;
    #[c2rust::src_loc = "1110:5"]
    pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_3 = 262144;
    #[c2rust::src_loc = "1106:5"]
    pub const XML_PARSE_COMPACT: C2RustUnnamed_3 = 65536;
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed_3 = 2048;
    #[c2rust::src_loc = "1104:5"]
    pub const XML_PARSE_NOCDATA: C2RustUnnamed_3 = 16384;
    #[c2rust::src_loc = "1102:5"]
    pub const XML_PARSE_NODICT: C2RustUnnamed_3 = 4096;
    #[c2rust::src_loc = "1099:5"]
    pub const XML_PARSE_SAX1: C2RustUnnamed_3 = 512;
    #[c2rust::src_loc = "1095:5"]
    pub const XML_PARSE_NOERROR: C2RustUnnamed_3 = 32;
    #[c2rust::src_loc = "1096:5"]
    pub const XML_PARSE_NOWARNING: C2RustUnnamed_3 = 64;
    #[c2rust::src_loc = "1098:5"]
    pub const XML_PARSE_NOBLANKS: C2RustUnnamed_3 = 256;
    #[c2rust::src_loc = "1097:5"]
    pub const XML_PARSE_PEDANTIC: C2RustUnnamed_3 = 128;
    #[c2rust::src_loc = "1090:5"]
    pub const XML_PARSE_RECOVER: C2RustUnnamed_3 = 1;
    #[c2rust::src_loc = "1089:9"]
    pub type C2RustUnnamed_3 = std::ffi::c_uint;
    #[c2rust::src_loc = "1105:5"]
    pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_3 = 32768;
    #[c2rust::src_loc = "1100:5"]
    pub const XML_PARSE_XINCLUDE: C2RustUnnamed_3 = 1024;
    #[c2rust::src_loc = "1198:9"]
    pub type xmlFeature = std::ffi::c_uint;
    #[c2rust::src_loc = "1232:5"]
    pub const XML_WITH_NONE: xmlFeature = 99999;
    #[c2rust::src_loc = "1231:5"]
    pub const XML_WITH_LZMA: xmlFeature = 33;
    #[c2rust::src_loc = "1230:5"]
    pub const XML_WITH_ICU: xmlFeature = 32;
    #[c2rust::src_loc = "1229:5"]
    pub const XML_WITH_ZLIB: xmlFeature = 31;
    #[c2rust::src_loc = "1228:5"]
    pub const XML_WITH_DEBUG_RUN: xmlFeature = 30;
    #[c2rust::src_loc = "1227:5"]
    pub const XML_WITH_DEBUG_MEM: xmlFeature = 29;
    #[c2rust::src_loc = "1226:5"]
    pub const XML_WITH_DEBUG: xmlFeature = 28;
    #[c2rust::src_loc = "1225:5"]
    pub const XML_WITH_MODULES: xmlFeature = 27;
    #[c2rust::src_loc = "1224:5"]
    pub const XML_WITH_SCHEMATRON: xmlFeature = 26;
    #[c2rust::src_loc = "1223:5"]
    pub const XML_WITH_SCHEMAS: xmlFeature = 25;
    #[c2rust::src_loc = "1222:5"]
    pub const XML_WITH_EXPR: xmlFeature = 24;
    #[c2rust::src_loc = "1221:5"]
    pub const XML_WITH_AUTOMATA: xmlFeature = 23;
    #[c2rust::src_loc = "1220:5"]
    pub const XML_WITH_REGEXP: xmlFeature = 22;
    #[c2rust::src_loc = "1219:5"]
    pub const XML_WITH_UNICODE: xmlFeature = 21;
    #[c2rust::src_loc = "1218:5"]
    pub const XML_WITH_ISO8859X: xmlFeature = 20;
    #[c2rust::src_loc = "1217:5"]
    pub const XML_WITH_ICONV: xmlFeature = 19;
    #[c2rust::src_loc = "1216:5"]
    pub const XML_WITH_XINCLUDE: xmlFeature = 18;
    #[c2rust::src_loc = "1215:5"]
    pub const XML_WITH_XPTR: xmlFeature = 17;
    #[c2rust::src_loc = "1214:5"]
    pub const XML_WITH_XPATH: xmlFeature = 16;
    #[c2rust::src_loc = "1213:5"]
    pub const XML_WITH_CATALOG: xmlFeature = 15;
    #[c2rust::src_loc = "1212:5"]
    pub const XML_WITH_C14N: xmlFeature = 14;
    #[c2rust::src_loc = "1211:5"]
    pub const XML_WITH_LEGACY: xmlFeature = 13;
    #[c2rust::src_loc = "1210:5"]
    pub const XML_WITH_HTML: xmlFeature = 12;
    #[c2rust::src_loc = "1209:5"]
    pub const XML_WITH_VALID: xmlFeature = 11;
    #[c2rust::src_loc = "1208:5"]
    pub const XML_WITH_HTTP: xmlFeature = 10;
    #[c2rust::src_loc = "1207:5"]
    pub const XML_WITH_FTP: xmlFeature = 9;
    #[c2rust::src_loc = "1206:5"]
    pub const XML_WITH_SAX1: xmlFeature = 8;
    #[c2rust::src_loc = "1205:5"]
    pub const XML_WITH_WRITER: xmlFeature = 7;
    #[c2rust::src_loc = "1204:5"]
    pub const XML_WITH_PATTERN: xmlFeature = 6;
    #[c2rust::src_loc = "1203:5"]
    pub const XML_WITH_READER: xmlFeature = 5;
    #[c2rust::src_loc = "1202:5"]
    pub const XML_WITH_PUSH: xmlFeature = 4;
    #[c2rust::src_loc = "1201:5"]
    pub const XML_WITH_OUTPUT: xmlFeature = 3;
    #[c2rust::src_loc = "1200:5"]
    pub const XML_WITH_TREE: xmlFeature = 2;
    #[c2rust::src_loc = "1199:5"]
    pub const XML_WITH_THREAD: xmlFeature = 1;
    #[c2rust::src_loc = "139:9"]
    pub const XML_DETECT_IDS: std::ffi::c_int = 2 as std::ffi::c_int;
    #[c2rust::src_loc = "148:9"]
    pub const XML_COMPLETE_ATTRS: std::ffi::c_int = 4 as std::ffi::c_int;
    #[c2rust::src_loc = "156:9"]
    pub const XML_SKIP_IDS: std::ffi::c_int = 8 as std::ffi::c_int;
    #[c2rust::src_loc = "671:9"]
    pub const XML_SAX2_MAGIC: std::ffi::c_uint = 0xdeedbeaf as std::ffi::c_uint;
    use super::dict_h::xmlDictPtr;
    use super::encoding_h::xmlCharEncoding;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer,
        xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "833:11"]
        pub fn xmlParserInputGrow(in_0: xmlParserInputPtr, len: std::ffi::c_int)
            -> std::ffi::c_int;
        #[c2rust::src_loc = "976:11"]
        pub fn xmlNewParserCtxt() -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "980:11"]
        pub fn xmlClearParserCtxt(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "982:11"]
        pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "1039:11"]
        pub fn xmlNewIOInputStream(
            ctxt: xmlParserCtxtPtr,
            input: xmlParserInputBufferPtr,
            enc: xmlCharEncoding,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "1050:11"]
        pub fn xmlInitNodeInfoSeq(seq: xmlParserNodeInfoSeqPtr);
        #[c2rust::src_loc = "1057:11"]
        pub fn xmlParserAddNodeInfo(ctxt: xmlParserCtxtPtr, info: xmlParserNodeInfoPtr);
        #[c2rust::src_loc = "1069:11"]
        pub fn xmlLoadExternalEntity(
            URL: *const std::ffi::c_char,
            ID: *const std::ffi::c_char,
            ctxt: xmlParserCtxtPtr,
        ) -> xmlParserInputPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:52"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::__stddef_size_t_h::size_t;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
        #[c2rust::src_loc = "30:11"]
        pub fn xmlInitializeDict() -> std::ffi::c_int;
        #[c2rust::src_loc = "37:11"]
        pub fn xmlDictSetLimit(dict: xmlDictPtr, limit: size_t) -> size_t;
        #[c2rust::src_loc = "44:11"]
        pub fn xmlDictReference(dict: xmlDictPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlDictFree(dict: xmlDictPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlDictLookup(
            dict: xmlDictPtr,
            name: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "64:11"]
        pub fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlDictCleanup();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:52"]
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
    pub type C2RustUnnamed_2 = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed_2 = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed_2 = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed_2 = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed_2 = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed_2 = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed_2 = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed_2 = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed_2 = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed_2 = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed_2 = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed_2 = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed_2 = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed_2 = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed_2 = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed_2 = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed_2 = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed_2 = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed_2 = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed_2 = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed_2 = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed_2 = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed_2 = 9;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed_2 = 8;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed_2 = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed_2 = 6;
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed_2 = 5;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed_2 = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed_2 = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed_2 = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed_2 = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed_2 = 0;
    #[c2rust::src_loc = "99:9"]
    pub type xmlParserErrors = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: xmlParserErrors = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: xmlParserErrors = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: xmlParserErrors = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: xmlParserErrors = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: xmlParserErrors = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: xmlParserErrors = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: xmlParserErrors = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: xmlParserErrors = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: xmlParserErrors = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: xmlParserErrors = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: xmlParserErrors = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: xmlParserErrors = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: xmlParserErrors = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: xmlParserErrors = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: xmlParserErrors = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: xmlParserErrors = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: xmlParserErrors = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: xmlParserErrors = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: xmlParserErrors = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: xmlParserErrors = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: xmlParserErrors = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: xmlParserErrors = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: xmlParserErrors = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: xmlParserErrors = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: xmlParserErrors = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: xmlParserErrors = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: xmlParserErrors = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: xmlParserErrors = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: xmlParserErrors = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: xmlParserErrors = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: xmlParserErrors = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: xmlParserErrors = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: xmlParserErrors = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: xmlParserErrors = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: xmlParserErrors = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: xmlParserErrors = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: xmlParserErrors = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: xmlParserErrors = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: xmlParserErrors = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: xmlParserErrors = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: xmlParserErrors = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: xmlParserErrors = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: xmlParserErrors = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: xmlParserErrors = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: xmlParserErrors = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: xmlParserErrors = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: xmlParserErrors = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: xmlParserErrors = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: xmlParserErrors = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: xmlParserErrors = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: xmlParserErrors = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: xmlParserErrors = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: xmlParserErrors = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: xmlParserErrors = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: xmlParserErrors = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: xmlParserErrors = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: xmlParserErrors = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: xmlParserErrors = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: xmlParserErrors = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: xmlParserErrors = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: xmlParserErrors = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: xmlParserErrors = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: xmlParserErrors = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: xmlParserErrors = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: xmlParserErrors = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: xmlParserErrors = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: xmlParserErrors = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: xmlParserErrors = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: xmlParserErrors = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: xmlParserErrors = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: xmlParserErrors = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: xmlParserErrors = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: xmlParserErrors = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: xmlParserErrors = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: xmlParserErrors = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: xmlParserErrors = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: xmlParserErrors = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: xmlParserErrors = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: xmlParserErrors = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: xmlParserErrors = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: xmlParserErrors = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: xmlParserErrors = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: xmlParserErrors = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: xmlParserErrors = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: xmlParserErrors = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: xmlParserErrors = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: xmlParserErrors = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: xmlParserErrors = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: xmlParserErrors = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: xmlParserErrors = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: xmlParserErrors = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: xmlParserErrors = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: xmlParserErrors = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: xmlParserErrors = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: xmlParserErrors = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: xmlParserErrors = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: xmlParserErrors = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: xmlParserErrors = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: xmlParserErrors = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: xmlParserErrors = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: xmlParserErrors = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: xmlParserErrors = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: xmlParserErrors = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: xmlParserErrors = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: xmlParserErrors = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: xmlParserErrors = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: xmlParserErrors = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: xmlParserErrors = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: xmlParserErrors = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: xmlParserErrors = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: xmlParserErrors = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: xmlParserErrors = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: xmlParserErrors = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: xmlParserErrors = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: xmlParserErrors = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: xmlParserErrors = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: xmlParserErrors = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: xmlParserErrors = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: xmlParserErrors = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: xmlParserErrors = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: xmlParserErrors = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: xmlParserErrors = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: xmlParserErrors = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: xmlParserErrors = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: xmlParserErrors = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: xmlParserErrors = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: xmlParserErrors = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: xmlParserErrors = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: xmlParserErrors = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: xmlParserErrors = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: xmlParserErrors = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: xmlParserErrors = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: xmlParserErrors = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: xmlParserErrors = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: xmlParserErrors = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: xmlParserErrors = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: xmlParserErrors = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: xmlParserErrors = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: xmlParserErrors = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: xmlParserErrors = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: xmlParserErrors = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: xmlParserErrors = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: xmlParserErrors = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: xmlParserErrors = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: xmlParserErrors = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: xmlParserErrors = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: xmlParserErrors = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: xmlParserErrors = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: xmlParserErrors = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: xmlParserErrors = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: xmlParserErrors = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: xmlParserErrors = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: xmlParserErrors = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: xmlParserErrors = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: xmlParserErrors = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: xmlParserErrors = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: xmlParserErrors = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: xmlParserErrors = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: xmlParserErrors = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: xmlParserErrors = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: xmlParserErrors = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: xmlParserErrors = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: xmlParserErrors = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: xmlParserErrors = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: xmlParserErrors = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: xmlParserErrors = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: xmlParserErrors = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: xmlParserErrors = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: xmlParserErrors = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: xmlParserErrors = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: xmlParserErrors = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: xmlParserErrors = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: xmlParserErrors = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: xmlParserErrors = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: xmlParserErrors = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: xmlParserErrors = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: xmlParserErrors = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: xmlParserErrors = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: xmlParserErrors = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: xmlParserErrors = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: xmlParserErrors = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: xmlParserErrors = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: xmlParserErrors = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: xmlParserErrors = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: xmlParserErrors = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: xmlParserErrors = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: xmlParserErrors = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: xmlParserErrors = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: xmlParserErrors = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: xmlParserErrors = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: xmlParserErrors = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: xmlParserErrors = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: xmlParserErrors = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: xmlParserErrors = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: xmlParserErrors = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: xmlParserErrors = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: xmlParserErrors = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: xmlParserErrors = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: xmlParserErrors = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: xmlParserErrors = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: xmlParserErrors = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: xmlParserErrors = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: xmlParserErrors = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: xmlParserErrors = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: xmlParserErrors = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: xmlParserErrors = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: xmlParserErrors = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: xmlParserErrors = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: xmlParserErrors = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: xmlParserErrors = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: xmlParserErrors = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: xmlParserErrors = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: xmlParserErrors = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: xmlParserErrors = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: xmlParserErrors = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: xmlParserErrors = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: xmlParserErrors = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: xmlParserErrors = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: xmlParserErrors = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: xmlParserErrors = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: xmlParserErrors = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: xmlParserErrors = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: xmlParserErrors = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: xmlParserErrors = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: xmlParserErrors = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: xmlParserErrors = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: xmlParserErrors = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: xmlParserErrors = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: xmlParserErrors = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: xmlParserErrors = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: xmlParserErrors = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: xmlParserErrors = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: xmlParserErrors = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: xmlParserErrors = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: xmlParserErrors = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: xmlParserErrors = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: xmlParserErrors = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: xmlParserErrors = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: xmlParserErrors = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: xmlParserErrors = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: xmlParserErrors = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: xmlParserErrors = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: xmlParserErrors = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: xmlParserErrors = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: xmlParserErrors = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: xmlParserErrors = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: xmlParserErrors = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: xmlParserErrors = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: xmlParserErrors = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: xmlParserErrors = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: xmlParserErrors = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: xmlParserErrors = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: xmlParserErrors = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: xmlParserErrors = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: xmlParserErrors = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: xmlParserErrors = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: xmlParserErrors = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: xmlParserErrors = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: xmlParserErrors = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: xmlParserErrors = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: xmlParserErrors = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: xmlParserErrors = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: xmlParserErrors = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: xmlParserErrors = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: xmlParserErrors = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: xmlParserErrors = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: xmlParserErrors = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: xmlParserErrors = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: xmlParserErrors = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: xmlParserErrors = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: xmlParserErrors = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: xmlParserErrors = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: xmlParserErrors = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: xmlParserErrors = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: xmlParserErrors = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: xmlParserErrors = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: xmlParserErrors = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: xmlParserErrors = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: xmlParserErrors = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: xmlParserErrors = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: xmlParserErrors = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: xmlParserErrors = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: xmlParserErrors = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: xmlParserErrors = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: xmlParserErrors = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: xmlParserErrors = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: xmlParserErrors = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: xmlParserErrors = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: xmlParserErrors = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: xmlParserErrors = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: xmlParserErrors = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: xmlParserErrors = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: xmlParserErrors = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: xmlParserErrors = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: xmlParserErrors = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: xmlParserErrors = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: xmlParserErrors = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: xmlParserErrors = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: xmlParserErrors = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: xmlParserErrors = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: xmlParserErrors = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: xmlParserErrors = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: xmlParserErrors = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: xmlParserErrors = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: xmlParserErrors = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: xmlParserErrors = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: xmlParserErrors = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: xmlParserErrors = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: xmlParserErrors = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: xmlParserErrors = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: xmlParserErrors = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: xmlParserErrors = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: xmlParserErrors = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: xmlParserErrors = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: xmlParserErrors = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: xmlParserErrors = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: xmlParserErrors = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: xmlParserErrors = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: xmlParserErrors = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: xmlParserErrors = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: xmlParserErrors = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: xmlParserErrors = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: xmlParserErrors = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: xmlParserErrors = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: xmlParserErrors = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: xmlParserErrors = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: xmlParserErrors = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: xmlParserErrors = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: xmlParserErrors = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: xmlParserErrors = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: xmlParserErrors = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: xmlParserErrors = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: xmlParserErrors = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: xmlParserErrors = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: xmlParserErrors = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: xmlParserErrors = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: xmlParserErrors = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: xmlParserErrors = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: xmlParserErrors = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: xmlParserErrors = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: xmlParserErrors = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: xmlParserErrors = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: xmlParserErrors = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: xmlParserErrors = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: xmlParserErrors = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: xmlParserErrors = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: xmlParserErrors = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: xmlParserErrors = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: xmlParserErrors = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: xmlParserErrors = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: xmlParserErrors = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: xmlParserErrors = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: xmlParserErrors = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: xmlParserErrors = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: xmlParserErrors = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: xmlParserErrors = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: xmlParserErrors = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: xmlParserErrors = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: xmlParserErrors = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: xmlParserErrors = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: xmlParserErrors = 1600;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: xmlParserErrors = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: xmlParserErrors = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: xmlParserErrors = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: xmlParserErrors = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: xmlParserErrors = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: xmlParserErrors = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: xmlParserErrors = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: xmlParserErrors = 1549;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: xmlParserErrors = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: xmlParserErrors = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: xmlParserErrors = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: xmlParserErrors = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: xmlParserErrors = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: xmlParserErrors = 1543;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: xmlParserErrors = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: xmlParserErrors = 1541;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: xmlParserErrors = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: xmlParserErrors = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: xmlParserErrors = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: xmlParserErrors = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: xmlParserErrors = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: xmlParserErrors = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: xmlParserErrors = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: xmlParserErrors = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: xmlParserErrors = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: xmlParserErrors = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: xmlParserErrors = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: xmlParserErrors = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: xmlParserErrors = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: xmlParserErrors = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: xmlParserErrors = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: xmlParserErrors = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: xmlParserErrors = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: xmlParserErrors = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: xmlParserErrors = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: xmlParserErrors = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: xmlParserErrors = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: xmlParserErrors = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: xmlParserErrors = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: xmlParserErrors = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: xmlParserErrors = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: xmlParserErrors = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: xmlParserErrors = 1514;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: xmlParserErrors = 1513;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: xmlParserErrors = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: xmlParserErrors = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: xmlParserErrors = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: xmlParserErrors = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: xmlParserErrors = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: xmlParserErrors = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: xmlParserErrors = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: xmlParserErrors = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: xmlParserErrors = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: xmlParserErrors = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: xmlParserErrors = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: xmlParserErrors = 1501;
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: xmlParserErrors = 1500;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: xmlParserErrors = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: xmlParserErrors = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: xmlParserErrors = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: xmlParserErrors = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: xmlParserErrors = 1400;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: xmlParserErrors = 1303;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: xmlParserErrors = 1302;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: xmlParserErrors = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: xmlParserErrors = 1300;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: xmlParserErrors = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: xmlParserErrors = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: xmlParserErrors = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: xmlParserErrors = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: xmlParserErrors = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: xmlParserErrors = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: xmlParserErrors = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: xmlParserErrors = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: xmlParserErrors = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: xmlParserErrors = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: xmlParserErrors = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: xmlParserErrors = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: xmlParserErrors = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: xmlParserErrors = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: xmlParserErrors = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: xmlParserErrors = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: xmlParserErrors = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: xmlParserErrors = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: xmlParserErrors = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: xmlParserErrors = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: xmlParserErrors = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: xmlParserErrors = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: xmlParserErrors = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: xmlParserErrors = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: xmlParserErrors = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: xmlParserErrors = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: xmlParserErrors = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: xmlParserErrors = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: xmlParserErrors = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: xmlParserErrors = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: xmlParserErrors = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: xmlParserErrors = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: xmlParserErrors = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: xmlParserErrors = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: xmlParserErrors = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: xmlParserErrors = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: xmlParserErrors = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: xmlParserErrors = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: xmlParserErrors = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: xmlParserErrors = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: xmlParserErrors = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: xmlParserErrors = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: xmlParserErrors = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: xmlParserErrors = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: xmlParserErrors = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: xmlParserErrors = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: xmlParserErrors = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: xmlParserErrors = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: xmlParserErrors = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: xmlParserErrors = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: xmlParserErrors = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: xmlParserErrors = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: xmlParserErrors = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: xmlParserErrors = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: xmlParserErrors = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: xmlParserErrors = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: xmlParserErrors = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: xmlParserErrors = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: xmlParserErrors = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: xmlParserErrors = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: xmlParserErrors = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: xmlParserErrors = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: xmlParserErrors = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: xmlParserErrors = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: xmlParserErrors = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: xmlParserErrors = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: xmlParserErrors = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: xmlParserErrors = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: xmlParserErrors = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: xmlParserErrors = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: xmlParserErrors = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: xmlParserErrors = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: xmlParserErrors = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: xmlParserErrors = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: xmlParserErrors = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: xmlParserErrors = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: xmlParserErrors = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: xmlParserErrors = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: xmlParserErrors = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: xmlParserErrors = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: xmlParserErrors = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: xmlParserErrors = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: xmlParserErrors = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: xmlParserErrors = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: xmlParserErrors = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: xmlParserErrors = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: xmlParserErrors = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: xmlParserErrors = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: xmlParserErrors = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: xmlParserErrors = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: xmlParserErrors = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: xmlParserErrors = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: xmlParserErrors = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: xmlParserErrors = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: xmlParserErrors = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: xmlParserErrors = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: xmlParserErrors = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: xmlParserErrors = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: xmlParserErrors = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: xmlParserErrors = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: xmlParserErrors = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: xmlParserErrors = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: xmlParserErrors = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: xmlParserErrors = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: xmlParserErrors = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: xmlParserErrors = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: xmlParserErrors = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: xmlParserErrors = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: xmlParserErrors = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: xmlParserErrors = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: xmlParserErrors = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: xmlParserErrors = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: xmlParserErrors = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: xmlParserErrors = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: xmlParserErrors = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: xmlParserErrors = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: xmlParserErrors = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: xmlParserErrors = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: xmlParserErrors = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: xmlParserErrors = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: xmlParserErrors = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: xmlParserErrors = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: xmlParserErrors = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: xmlParserErrors = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: xmlParserErrors = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: xmlParserErrors = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: xmlParserErrors = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: xmlParserErrors = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: xmlParserErrors = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: xmlParserErrors = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: xmlParserErrors = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: xmlParserErrors = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: xmlParserErrors = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: xmlParserErrors = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: xmlParserErrors = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: xmlParserErrors = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: xmlParserErrors = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: xmlParserErrors = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: xmlParserErrors = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: xmlParserErrors = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: xmlParserErrors = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: xmlParserErrors = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: xmlParserErrors = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: xmlParserErrors = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: xmlParserErrors = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: xmlParserErrors = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: xmlParserErrors = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: xmlParserErrors = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: xmlParserErrors = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: xmlParserErrors = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: xmlParserErrors = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: xmlParserErrors = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: xmlParserErrors = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: xmlParserErrors = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: xmlParserErrors = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: xmlParserErrors = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: xmlParserErrors = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: xmlParserErrors = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: xmlParserErrors = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: xmlParserErrors = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: xmlParserErrors = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: xmlParserErrors = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: xmlParserErrors = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: xmlParserErrors = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: xmlParserErrors = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: xmlParserErrors = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: xmlParserErrors = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: xmlParserErrors = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: xmlParserErrors = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: xmlParserErrors = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: xmlParserErrors = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: xmlParserErrors = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: xmlParserErrors = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: xmlParserErrors = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: xmlParserErrors = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: xmlParserErrors = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: xmlParserErrors = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: xmlParserErrors = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: xmlParserErrors = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: xmlParserErrors = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: xmlParserErrors = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: xmlParserErrors = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: xmlParserErrors = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: xmlParserErrors = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: xmlParserErrors = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: xmlParserErrors = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: xmlParserErrors = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: xmlParserErrors = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: xmlParserErrors = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: xmlParserErrors = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: xmlParserErrors = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: xmlParserErrors = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: xmlParserErrors = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: xmlParserErrors = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: xmlParserErrors = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: xmlParserErrors = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: xmlParserErrors = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: xmlParserErrors = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: xmlParserErrors = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: xmlParserErrors = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: xmlParserErrors = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: xmlParserErrors = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: xmlParserErrors = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: xmlParserErrors = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: xmlParserErrors = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: xmlParserErrors = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: xmlParserErrors = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: xmlParserErrors = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: xmlParserErrors = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: xmlParserErrors = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: xmlParserErrors = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: xmlParserErrors = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: xmlParserErrors = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: xmlParserErrors = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: xmlParserErrors = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: xmlParserErrors = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: xmlParserErrors = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: xmlParserErrors = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: xmlParserErrors = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: xmlParserErrors = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: xmlParserErrors = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: xmlParserErrors = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: xmlParserErrors = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: xmlParserErrors = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: xmlParserErrors = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: xmlParserErrors = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: xmlParserErrors = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: xmlParserErrors = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: xmlParserErrors = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: xmlParserErrors = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: xmlParserErrors = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: xmlParserErrors = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: xmlParserErrors = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: xmlParserErrors = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: xmlParserErrors = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: xmlParserErrors = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: xmlParserErrors = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: xmlParserErrors = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: xmlParserErrors = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: xmlParserErrors = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: xmlParserErrors = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: xmlParserErrors = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: xmlParserErrors = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: xmlParserErrors = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: xmlParserErrors = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: xmlParserErrors = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: xmlParserErrors = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: xmlParserErrors = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: xmlParserErrors = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: xmlParserErrors = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: xmlParserErrors = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: xmlParserErrors = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: xmlParserErrors = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: xmlParserErrors = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: xmlParserErrors = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: xmlParserErrors = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: xmlParserErrors = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: xmlParserErrors = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: xmlParserErrors = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: xmlParserErrors = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: xmlParserErrors = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: xmlParserErrors = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: xmlParserErrors = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: xmlParserErrors = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: xmlParserErrors = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: xmlParserErrors = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: xmlParserErrors = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: xmlParserErrors = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: xmlParserErrors = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: xmlParserErrors = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: xmlParserErrors = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: xmlParserErrors = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: xmlParserErrors = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: xmlParserErrors = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: xmlParserErrors = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: xmlParserErrors = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: xmlParserErrors = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: xmlParserErrors = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: xmlParserErrors = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: xmlParserErrors = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: xmlParserErrors = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: xmlParserErrors = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: xmlParserErrors = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: xmlParserErrors = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: xmlParserErrors = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: xmlParserErrors = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: xmlParserErrors = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: xmlParserErrors = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: xmlParserErrors = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: xmlParserErrors = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: xmlParserErrors = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: xmlParserErrors = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: xmlParserErrors = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: xmlParserErrors = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: xmlParserErrors = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: xmlParserErrors = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: xmlParserErrors = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: xmlParserErrors = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: xmlParserErrors = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: xmlParserErrors = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: xmlParserErrors = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: xmlParserErrors = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: xmlParserErrors = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: xmlParserErrors = 3;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: xmlParserErrors = 2;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: xmlParserErrors = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: xmlParserErrors = 0;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "865:11"]
        pub fn initGenericErrorDefaultFunc(handler: *mut xmlGenericErrorFunc);
        #[c2rust::src_loc = "901:11"]
        pub fn xmlResetLastError();
        #[c2rust::src_loc = "907:11"]
        pub fn xmlResetError(err: xmlErrorPtr);
        #[c2rust::src_loc = "909:11"]
        pub fn xmlCopyError(from: xmlErrorPtr, to: xmlErrorPtr) -> std::ffi::c_int;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:52"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "99:1"]
    pub type xmlHashScannerFull = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    use super::dict_h::{xmlDict, xmlDictPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "108:11"]
        pub fn xmlHashCreateDict(size: std::ffi::c_int, dict: xmlDictPtr) -> xmlHashTablePtr;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlHashFree(table: xmlHashTablePtr, f: xmlHashDeallocator);
        #[c2rust::src_loc = "114:11"]
        pub fn xmlHashDefaultDeallocator(entry: *mut std::ffi::c_void, name: *const xmlChar);
        #[c2rust::src_loc = "130:11"]
        pub fn xmlHashAddEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "135:11"]
        pub fn xmlHashUpdateEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "161:11"]
        pub fn xmlHashRemoveEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "175:11"]
        pub fn xmlHashLookup2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "188:11"]
        pub fn xmlHashQLookup2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            prefix: *const xmlChar,
            name2: *const xmlChar,
            prefix2: *const xmlChar,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "209:11"]
        pub fn xmlHashSize(table: xmlHashTablePtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "222:11"]
        pub fn xmlHashScanFull(
            table: xmlHashTablePtr,
            f: xmlHashScannerFull,
            data: *mut std::ffi::c_void,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:52"]
pub mod valid_h {
    #[c2rust::src_loc = "80:1"]
    pub type xmlValidCtxt = _xmlValidCtxt;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "82:8"]
    pub struct _xmlValidCtxt {
        pub userData: *mut std::ffi::c_void,
        pub error: xmlValidityErrorFunc,
        pub warning: xmlValidityWarningFunc,
        pub node: xmlNodePtr,
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
        pub finishDtd: std::ffi::c_uint,
        pub doc: xmlDocPtr,
        pub valid: std::ffi::c_int,
        pub vstate: *mut xmlValidState,
        pub vstateNr: std::ffi::c_int,
        pub vstateMax: std::ffi::c_int,
        pub vstateTab: *mut xmlValidState,
        pub am: xmlAutomataPtr,
        pub state: xmlAutomataStatePtr,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlValidState = _xmlValidState;
    #[c2rust::src_loc = "57:1"]
    pub type xmlValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "81:1"]
    pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
    use super::tree_h::{
        xmlDoc, xmlDocPtr, xmlElementContent, xmlElementContentPtr, xmlElementContentType,
        xmlEnumeration, xmlEnumerationPtr, xmlNode, xmlNodePtr,
    };
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "184:11"]
        pub fn xmlNewDocElementContent(
            doc: xmlDocPtr,
            name: *const xmlChar,
            type_0: xmlElementContentType,
        ) -> xmlElementContentPtr;
        #[c2rust::src_loc = "191:11"]
        pub fn xmlFreeDocElementContent(doc: xmlDocPtr, cur: xmlElementContentPtr);
        #[c2rust::src_loc = "231:11"]
        pub fn xmlCreateEnumeration(name: *const xmlChar) -> xmlEnumerationPtr;
        #[c2rust::src_loc = "233:11"]
        pub fn xmlFreeEnumeration(cur: xmlEnumerationPtr);
        #[c2rust::src_loc = "314:11"]
        pub fn xmlValidateRoot(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "353:11"]
        pub fn xmlValidateElement(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "386:11"]
        pub fn xmlIsMixedElement(doc: xmlDocPtr, name: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:52"]
pub mod xmlautomata_h {
    #[c2rust::src_loc = "38:1"]
    pub type xmlAutomataStatePtr = *mut xmlAutomataState;
    #[c2rust::src_loc = "37:1"]
    pub type xmlAutomataState = _xmlAutomataState;
    #[c2rust::src_loc = "30:1"]
    pub type xmlAutomataPtr = *mut xmlAutomata;
    #[c2rust::src_loc = "29:1"]
    pub type xmlAutomata = _xmlAutomata;
    extern "C" {
        #[c2rust::src_loc = "37:16"]
        pub type _xmlAutomataState;
        #[c2rust::src_loc = "29:16"]
        pub type _xmlAutomata;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:52"]
pub mod entities_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "38:8"]
    pub struct _xmlEntity {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDtd,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub orig: *mut xmlChar,
        pub content: *mut xmlChar,
        pub length: std::ffi::c_int,
        pub etype: xmlEntityType,
        pub ExternalID: *const xmlChar,
        pub SystemID: *const xmlChar,
        pub nexte: *mut _xmlEntity,
        pub URI: *const xmlChar,
        pub owner: std::ffi::c_int,
        pub checked: std::ffi::c_int,
    }
    #[c2rust::src_loc = "24:9"]
    pub type xmlEntityType = std::ffi::c_uint;
    #[c2rust::src_loc = "30:5"]
    pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
    #[c2rust::src_loc = "29:5"]
    pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
    #[c2rust::src_loc = "28:5"]
    pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
    #[c2rust::src_loc = "27:5"]
    pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
    #[c2rust::src_loc = "26:5"]
    pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
    #[c2rust::src_loc = "25:5"]
    pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
    use super::tree_h::{_xmlDoc, _xmlDtd, _xmlNode, xmlElementType, xmlEntityPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "103:11"]
        pub fn xmlGetPredefinedEntity(name: *const xmlChar) -> xmlEntityPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/catalog.h:65"]
pub mod catalog_h {
    #[c2rust::src_loc = "60:5"]
    pub const XML_CATA_ALLOW_ALL: xmlCatalogAllow = 3;
    #[c2rust::src_loc = "56:9"]
    pub type xmlCatalogAllow = std::ffi::c_uint;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CATA_ALLOW_DOCUMENT: xmlCatalogAllow = 2;
    #[c2rust::src_loc = "58:5"]
    pub const XML_CATA_ALLOW_GLOBAL: xmlCatalogAllow = 1;
    #[c2rust::src_loc = "57:5"]
    pub const XML_CATA_ALLOW_NONE: xmlCatalogAllow = 0;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "117:11"]
        pub fn xmlCatalogCleanup();
        #[c2rust::src_loc = "147:11"]
        pub fn xmlCatalogFreeLocal(catalogs: *mut std::ffi::c_void);
        #[c2rust::src_loc = "149:11"]
        pub fn xmlCatalogAddLocal(
            catalogs: *mut std::ffi::c_void,
            URL: *const xmlChar,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "168:11"]
        pub fn xmlCatalogGetDefaults() -> xmlCatalogAllow;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:57"]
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
        #[c2rust::src_loc = "80:33"]
        pub static xmlIsBaseCharGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "136:33"]
        pub static xmlIsCombiningGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "156:33"]
        pub static xmlIsDigitGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "176:33"]
        pub static xmlIsExtenderGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "191:31"]
        pub static xmlIsPubidChar_tab: [std::ffi::c_uchar; 256];
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:57"]
pub mod parserInternals_h {
    #[c2rust::src_loc = "596:1"]
    pub type xmlEntityReferenceFunc =
        Option<unsafe extern "C" fn(xmlEntityPtr, xmlNodePtr, xmlNodePtr) -> ()>;
    #[c2rust::src_loc = "53:9"]
    pub const XML_MAX_NAME_LENGTH: std::ffi::c_int = 50000 as std::ffi::c_int;
    #[c2rust::src_loc = "81:9"]
    pub const XML_MAX_NAMELEN: std::ffi::c_int = 100 as std::ffi::c_int;
    #[c2rust::src_loc = "507:9"]
    pub const XML_SUBSTITUTE_REF: std::ffi::c_int = 1 as std::ffi::c_int;
    #[c2rust::src_loc = "513:9"]
    pub const XML_SUBSTITUTE_PEREF: std::ffi::c_int = 2 as std::ffi::c_int;
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr};
    use super::tree_h::{
        xmlEntity, xmlEntityPtr, xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput,
        xmlParserInputPtr,
    };
    use super::xmlerror_h::{xmlParserErrors, XML_ERR_OK};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "336:11"]
        pub fn xmlSwitchEncoding(ctxt: xmlParserCtxtPtr, enc: xmlCharEncoding) -> std::ffi::c_int;
        #[c2rust::src_loc = "339:11"]
        pub fn xmlSwitchToEncoding(
            ctxt: xmlParserCtxtPtr,
            handler: xmlCharEncodingHandlerPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "349:11"]
        pub fn __xmlErrEncoding(
            ctxt: xmlParserCtxtPtr,
            xmlerr: xmlParserErrors,
            msg: *const std::ffi::c_char,
            str1: *const xmlChar,
            str2: *const xmlChar,
        );
        #[c2rust::src_loc = "360:11"]
        pub fn xmlNewStringInputStream(
            ctxt: xmlParserCtxtPtr,
            buffer: *const xmlChar,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "363:11"]
        pub fn xmlNewEntityInputStream(
            ctxt: xmlParserCtxtPtr,
            entity: xmlEntityPtr,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "371:11"]
        pub fn xmlFreeInputStream(input: xmlParserInputPtr);
        #[c2rust::src_loc = "376:11"]
        pub fn xmlNewInputStream(ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr;
        #[c2rust::src_loc = "554:11"]
        pub fn xmlStringCurrentChar(
            ctxt: xmlParserCtxtPtr,
            cur: *const xmlChar,
            len: *mut std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "563:11"]
        pub fn xmlCurrentChar(ctxt: xmlParserCtxtPtr, len: *mut std::ffi::c_int)
            -> std::ffi::c_int;
        #[c2rust::src_loc = "565:11"]
        pub fn xmlCopyCharMultiByte(out: *mut xmlChar, val: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "567:11"]
        pub fn xmlCopyChar(
            len: std::ffi::c_int,
            out: *mut xmlChar,
            val: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "570:11"]
        pub fn xmlNextChar(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "571:11"]
        pub fn xmlParserInputShrink(in_0: xmlParserInputPtr);
        #[c2rust::src_loc = "577:11"]
        pub fn htmlInitAutoClose();
        #[c2rust::src_loc = "636:11"]
        pub fn xmlErrMemory(ctxt: xmlParserCtxtPtr, extra: *const std::ffi::c_char);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:63"]
pub mod uri_h {
    #[c2rust::src_loc = "32:1"]
    pub type xmlURIPtr = *mut xmlURI;
    #[c2rust::src_loc = "31:1"]
    pub type xmlURI = _xmlURI;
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
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:57"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "186:5"]
    pub const HTML_PARSE_NOIMPLIED: C2RustUnnamed_4 = 8192;
    #[c2rust::src_loc = "28:1"]
    pub type htmlParserCtxtPtr = xmlParserCtxtPtr;
    #[c2rust::src_loc = "178:9"]
    pub type C2RustUnnamed_4 = std::ffi::c_uint;
    #[c2rust::src_loc = "188:5"]
    pub const HTML_PARSE_IGNORE_ENC: C2RustUnnamed_4 = 2097152;
    #[c2rust::src_loc = "187:5"]
    pub const HTML_PARSE_COMPACT: C2RustUnnamed_4 = 65536;
    #[c2rust::src_loc = "185:5"]
    pub const HTML_PARSE_NONET: C2RustUnnamed_4 = 2048;
    #[c2rust::src_loc = "184:5"]
    pub const HTML_PARSE_NOBLANKS: C2RustUnnamed_4 = 256;
    #[c2rust::src_loc = "183:5"]
    pub const HTML_PARSE_PEDANTIC: C2RustUnnamed_4 = 128;
    #[c2rust::src_loc = "182:5"]
    pub const HTML_PARSE_NOWARNING: C2RustUnnamed_4 = 64;
    #[c2rust::src_loc = "181:5"]
    pub const HTML_PARSE_NOERROR: C2RustUnnamed_4 = 32;
    #[c2rust::src_loc = "180:5"]
    pub const HTML_PARSE_NODEFDTD: C2RustUnnamed_4 = 4;
    #[c2rust::src_loc = "179:5"]
    pub const HTML_PARSE_RECOVER: C2RustUnnamed_4 = 1;
    use super::tree_h::xmlParserCtxtPtr;
    extern "C" {
        #[c2rust::src_loc = "111:11"]
        pub fn htmlCreateMemoryParserCtxt(
            buffer: *const std::ffi::c_char,
            size: std::ffi::c_int,
        ) -> htmlParserCtxtPtr;
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:39"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:39"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "98:1"]
        pub fn __htmlParseContent(ctx: *mut std::ffi::c_void);
        #[c2rust::src_loc = "104:1"]
        pub fn __xmlGlobalInitMutexLock();
        #[c2rust::src_loc = "105:1"]
        pub fn __xmlGlobalInitMutexUnlock();
        #[c2rust::src_loc = "118:1"]
        pub fn xmlInputReadCallbackNop(
            context: *mut std::ffi::c_void,
            buffer: *mut std::ffi::c_char,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:49"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "47:1"]
        pub fn memmove(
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
        #[c2rust::src_loc = "107:1"]
        pub fn memchr(
            __s: *const std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "159:1"]
        pub fn strncmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
            __n: size_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:52"]
pub mod threads_h {
    extern "C" {
        #[c2rust::src_loc = "60:11"]
        pub fn xmlInitThreads();
        #[c2rust::src_loc = "70:11"]
        pub fn xmlCleanupThreads();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:52"]
pub mod SAX2_h {
    use super::tree_h::xmlEntityPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlSAX2GetEntity(ctx: *mut std::ffi::c_void, name: *const xmlChar) -> xmlEntityPtr;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlSAX2EntityDecl(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            publicId: *const xmlChar,
            systemId: *const xmlChar,
            content: *mut xmlChar,
        );
        #[c2rust::src_loc = "104:11"]
        pub fn xmlSAX2StartElement(
            ctx: *mut std::ffi::c_void,
            fullname: *const xmlChar,
            atts: *mut *const xmlChar,
        );
        #[c2rust::src_loc = "108:11"]
        pub fn xmlSAX2EndElement(ctx: *mut std::ffi::c_void, name: *const xmlChar);
        #[c2rust::src_loc = "134:11"]
        pub fn xmlSAX2IgnorableWhitespace(
            ctx: *mut std::ffi::c_void,
            ch: *const xmlChar,
            len: std::ffi::c_int,
        );
        #[c2rust::src_loc = "164:11"]
        pub fn htmlDefaultSAXHandlerInit();
        #[c2rust::src_loc = "173:11"]
        pub fn xmlDefaultSAXHandlerInit();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:52"]
pub mod globals_h {
    use super::parser_h::xmlSAXHandlerV1;
    use super::tree_h::xmlSAXLocator;
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "27:11"]
        pub fn xmlInitGlobals();
        #[c2rust::src_loc = "28:11"]
        pub fn xmlCleanupGlobals();
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "316:11"]
        pub fn __xmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "324:11"]
        pub fn __xmlDefaultSAXLocator() -> *mut xmlSAXLocator;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
        #[c2rust::src_loc = "427:11"]
        pub fn __xmlParserDebugEntities() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemastypes.h:68"]
pub mod xmlschemastypes_h {
    extern "C" {
        #[c2rust::src_loc = "35:11"]
        pub fn xmlSchemaCleanupTypes();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/relaxng.h:69"]
pub mod relaxng_h {
    extern "C" {
        #[c2rust::src_loc = "121:11"]
        pub fn xmlRelaxNGCleanupTypes();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:87"]
pub mod buf_h {
    use super::__stddef_size_t_h::size_t;
    use super::tree_h::{xmlBuf, xmlBufPtr, xmlParserInput, xmlParserInputPtr};
    extern "C" {
        #[c2rust::src_loc = "49:1"]
        pub fn xmlBufIsEmpty(buf: xmlBufPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "64:1"]
        pub fn xmlBufResetInput(buf: xmlBufPtr, input: xmlParserInputPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "65:1"]
        pub fn xmlBufGetInputBase(buf: xmlBufPtr, input: xmlParserInputPtr) -> size_t;
        #[c2rust::src_loc = "66:1"]
        pub fn xmlBufSetInputBaseCur(
            buf: xmlBufPtr,
            input: xmlParserInputPtr,
            base: size_t,
            cur: size_t,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/enc.h:88"]
pub mod enc_h {
    use super::tree_h::{xmlParserInputBuffer, xmlParserInputBufferPtr};
    extern "C" {
        #[c2rust::src_loc = "24:1"]
        pub fn xmlCharEncInput(
            input: xmlParserInputBufferPtr,
            flush: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:14687"]
pub mod xpath_h {
    extern "C" {
        #[c2rust::src_loc = "554:11"]
        pub fn xmlXPathInit();
    }
}
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::__stddef_size_t_h::size_t;
use self::buf_h::{xmlBufGetInputBase, xmlBufIsEmpty, xmlBufResetInput, xmlBufSetInputBaseCur};
pub use self::catalog_h::{
    xmlCatalogAddLocal, xmlCatalogAllow, xmlCatalogCleanup, xmlCatalogFreeLocal,
    xmlCatalogGetDefaults, XML_CATA_ALLOW_ALL, XML_CATA_ALLOW_DOCUMENT, XML_CATA_ALLOW_GLOBAL,
    XML_CATA_ALLOW_NONE,
};
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
    xmlIsPubidChar_tab,
};
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictCleanup, xmlDictFree, xmlDictLookup, xmlDictOwns, xmlDictPtr,
    xmlDictReference, xmlDictSetLimit, xmlInitializeDict,
};
use self::enc_h::xmlCharEncInput;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, xmlCleanupCharEncodingHandlers,
    xmlDetectCharEncoding, xmlFindCharEncodingHandler, xmlInitCharEncodingHandlers,
    XML_CHAR_ENCODING_2022_JP, XML_CHAR_ENCODING_8859_1, XML_CHAR_ENCODING_8859_2,
    XML_CHAR_ENCODING_8859_3, XML_CHAR_ENCODING_8859_4, XML_CHAR_ENCODING_8859_5,
    XML_CHAR_ENCODING_8859_6, XML_CHAR_ENCODING_8859_7, XML_CHAR_ENCODING_8859_8,
    XML_CHAR_ENCODING_8859_9, XML_CHAR_ENCODING_ASCII, XML_CHAR_ENCODING_EBCDIC,
    XML_CHAR_ENCODING_ERROR, XML_CHAR_ENCODING_EUC_JP, XML_CHAR_ENCODING_NONE,
    XML_CHAR_ENCODING_SHIFT_JIS, XML_CHAR_ENCODING_UCS2, XML_CHAR_ENCODING_UCS4BE,
    XML_CHAR_ENCODING_UCS4LE, XML_CHAR_ENCODING_UCS4_2143, XML_CHAR_ENCODING_UCS4_3412,
    XML_CHAR_ENCODING_UTF16BE, XML_CHAR_ENCODING_UTF16LE, XML_CHAR_ENCODING_UTF8,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, xmlGetPredefinedEntity, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{
    __xmlDefaultSAXHandler, __xmlDefaultSAXLocator, __xmlGenericError, __xmlGenericErrorContext,
    __xmlParserDebugEntities, xmlCleanupGlobals, xmlFree, xmlInitGlobals, xmlMalloc,
    xmlMallocAtomic, xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry2, xmlHashCreateDict, xmlHashDeallocator,
    xmlHashDefaultDeallocator, xmlHashFree, xmlHashLookup2, xmlHashQLookup2, xmlHashRemoveEntry2,
    xmlHashScanFull, xmlHashScannerFull, xmlHashSize, xmlHashTable, xmlHashTablePtr,
    xmlHashUpdateEntry2,
};
pub use self::iconv_h::iconv_t;
use self::libxml_h::{
    __htmlParseContent, __xmlGlobalInitMutexLock, __xmlGlobalInitMutexUnlock,
    xmlInputReadCallbackNop,
};
pub use self::parserInternals_h::{
    __xmlErrEncoding, htmlInitAutoClose, xmlCopyChar, xmlCopyCharMultiByte, xmlCurrentChar,
    xmlEntityReferenceFunc, xmlErrMemory, xmlFreeInputStream, xmlNewEntityInputStream,
    xmlNewInputStream, xmlNewStringInputStream, xmlNextChar, xmlParserInputShrink,
    xmlStringCurrentChar, xmlSwitchEncoding, xmlSwitchToEncoding, XML_MAX_NAMELEN,
    XML_MAX_NAME_LENGTH, XML_SUBSTITUTE_PEREF, XML_SUBSTITUTE_REF,
};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXHandlerV1, _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc,
    commentSAXFunc, elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func,
    endElementSAXFunc, entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc,
    getEntitySAXFunc, getParameterEntitySAXFunc, hasExternalSubsetSAXFunc,
    hasInternalSubsetSAXFunc, ignorableWhitespaceSAXFunc, internalSubsetSAXFunc,
    isStandaloneSAXFunc, notationDeclSAXFunc, processingInstructionSAXFunc, referenceSAXFunc,
    resolveEntitySAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func,
    startElementSAXFunc, unparsedEntityDeclSAXFunc, warningSAXFunc, xmlClearParserCtxt, xmlFeature,
    xmlFreeParserCtxt, xmlInitNodeInfoSeq, xmlLoadExternalEntity, xmlNewIOInputStream,
    xmlNewParserCtxt, xmlParserAddNodeInfo, xmlParserInputDeallocate, xmlParserInputGrow,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoPtr,
    xmlParserNodeInfoSeq, xmlParserNodeInfoSeqPtr, xmlSAXHandlerV1, C2RustUnnamed_3,
    XML_COMPLETE_ATTRS, XML_DETECT_IDS, XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION,
    XML_PARSER_COMMENT, XML_PARSER_CONTENT, XML_PARSER_DTD, XML_PARSER_END_TAG,
    XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF, XML_PARSER_EPILOG,
    XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI, XML_PARSER_PROLOG,
    XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL,
    XML_PARSE_BIG_LINES, XML_PARSE_COMPACT, XML_PARSE_DOM, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD,
    XML_PARSE_DTDVALID, XML_PARSE_HUGE, XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX,
    XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA, XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR,
    XML_PARSE_NONET, XML_PARSE_NOWARNING, XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10,
    XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER,
    XML_PARSE_RECOVER, XML_PARSE_SAX, XML_PARSE_SAX1, XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE,
    XML_SAX2_MAGIC, XML_SKIP_IDS, XML_WITH_AUTOMATA, XML_WITH_C14N, XML_WITH_CATALOG,
    XML_WITH_DEBUG, XML_WITH_DEBUG_MEM, XML_WITH_DEBUG_RUN, XML_WITH_EXPR, XML_WITH_FTP,
    XML_WITH_HTML, XML_WITH_HTTP, XML_WITH_ICONV, XML_WITH_ICU, XML_WITH_ISO8859X, XML_WITH_LEGACY,
    XML_WITH_LZMA, XML_WITH_MODULES, XML_WITH_NONE, XML_WITH_OUTPUT, XML_WITH_PATTERN,
    XML_WITH_PUSH, XML_WITH_READER, XML_WITH_REGEXP, XML_WITH_SAX1, XML_WITH_SCHEMAS,
    XML_WITH_SCHEMATRON, XML_WITH_THREAD, XML_WITH_TREE, XML_WITH_UNICODE, XML_WITH_VALID,
    XML_WITH_WRITER, XML_WITH_XINCLUDE, XML_WITH_XPATH, XML_WITH_XPTR, XML_WITH_ZLIB,
};
use self::relaxng_h::xmlRelaxNGCleanupTypes;
use self::stdio_h::snprintf;
use self::string_h::{memchr, memcpy, memmove, memset, strlen, strncmp};
use self::threads_h::{xmlCleanupThreads, xmlInitThreads};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlBuffer, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode,
    _xmlNs, xmlAddChild, xmlAddChildList, xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf,
    xmlBufContent, xmlBufPtr, xmlBufUse, xmlBuffer, xmlBufferAdd, xmlBufferAllocationScheme,
    xmlBufferCreate, xmlBufferFree, xmlBufferPtr, xmlBuildQName, xmlCreateIntSubset, xmlDoc,
    xmlDocCopyNode, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr,
    xmlEnumeration, xmlEnumerationPtr, xmlFreeDoc, xmlFreeNode, xmlFreeNodeList, xmlGetLastChild,
    xmlNewComment, xmlNewDoc, xmlNewDocNode, xmlNewDtd, xmlNode, xmlNodeIsText, xmlNodePtr, xmlNs,
    xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer,
    xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocator,
    xmlSAXLocatorPtr, xmlSearchNsByHref, xmlSetTreeDoc, xmlSplitQName3, xmlUnlinkNode,
    C2RustUnnamed, C2RustUnnamed_0, C2RustUnnamed_1, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED,
    XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE,
    XML_ATTRIBUTE_NOTATION, XML_ATTRIBUTE_REQUIRED, XML_BUFFER_ALLOC_BOUNDED,
    XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT, XML_BUFFER_ALLOC_HYBRID,
    XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DOC_DTDVALID, XML_DOC_HTML, XML_DOC_INTERNAL, XML_DOC_NSVALID, XML_DOC_OLD10,
    XML_DOC_USERBUILT, XML_DOC_WELLFORMED, XML_DOC_XINCLUDE, XML_DTD_NODE,
    XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ELEMENT_TYPE_ANY, XML_ELEMENT_TYPE_ELEMENT, XML_ELEMENT_TYPE_EMPTY, XML_ELEMENT_TYPE_MIXED,
    XML_ELEMENT_TYPE_UNDEFINED, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::uri_h::{
    _xmlURI, xmlBuildURI, xmlCanonicPath, xmlFreeURI, xmlParseURI, xmlURI, xmlURIPtr,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlCreateEnumeration, xmlFreeDocElementContent,
    xmlFreeEnumeration, xmlIsMixedElement, xmlNewDocElementContent, xmlValidCtxt, xmlValidCtxtPtr,
    xmlValidState, xmlValidateElement, xmlValidateRoot, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xmlIO_h::{
    _xmlParserInputBuffer, xmlAllocParserInputBuffer, xmlCleanupInputCallbacks,
    xmlCleanupOutputCallbacks, xmlFreeParserInputBuffer, xmlInputCloseCallback,
    xmlInputReadCallback, xmlParserGetDirectory, xmlParserInputBufferCreateFd,
    xmlParserInputBufferCreateIO, xmlParserInputBufferCreateMem, xmlParserInputBufferPush,
    xmlRegisterDefaultInputCallbacks, xmlRegisterDefaultOutputCallbacks,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    __xmlRaiseError, _xmlError, initGenericErrorDefaultFunc, xmlCopyError, xmlError, xmlErrorLevel,
    xmlErrorPtr, xmlGenericErrorFunc, xmlParserErrors, xmlResetError, xmlResetLastError,
    xmlStructuredErrorFunc, C2RustUnnamed_2, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT,
    XML_C14N_CREATE_STACK, XML_C14N_INVALID_NODE, XML_C14N_RELATIVE_NAMESPACE,
    XML_C14N_REQUIRES_UTF8, XML_C14N_UNKNOW_NODE, XML_CATALOG_ENTRY_BROKEN,
    XML_CATALOG_MISSING_ATTR, XML_CATALOG_NOT_CATALOG, XML_CATALOG_PREFER_VALUE,
    XML_CATALOG_RECURSION, XML_CHECK_ENTITY_TYPE, XML_CHECK_FOUND_ATTRIBUTE, XML_CHECK_FOUND_CDATA,
    XML_CHECK_FOUND_COMMENT, XML_CHECK_FOUND_DOCTYPE, XML_CHECK_FOUND_ELEMENT,
    XML_CHECK_FOUND_ENTITY, XML_CHECK_FOUND_ENTITYREF, XML_CHECK_FOUND_FRAGMENT,
    XML_CHECK_FOUND_NOTATION, XML_CHECK_FOUND_PI, XML_CHECK_FOUND_TEXT, XML_CHECK_NAME_NOT_NULL,
    XML_CHECK_NOT_ATTR, XML_CHECK_NOT_ATTR_DECL, XML_CHECK_NOT_DTD, XML_CHECK_NOT_ELEM_DECL,
    XML_CHECK_NOT_ENTITY_DECL, XML_CHECK_NOT_NCNAME, XML_CHECK_NOT_NS_DECL, XML_CHECK_NOT_UTF8,
    XML_CHECK_NO_DICT, XML_CHECK_NO_DOC, XML_CHECK_NO_ELEM, XML_CHECK_NO_HREF, XML_CHECK_NO_NAME,
    XML_CHECK_NO_NEXT, XML_CHECK_NO_PARENT, XML_CHECK_NO_PREV, XML_CHECK_NS_ANCESTOR,
    XML_CHECK_NS_SCOPE, XML_CHECK_OUTSIDE_DICT, XML_CHECK_UNKNOWN_NODE, XML_CHECK_WRONG_DOC,
    XML_CHECK_WRONG_NAME, XML_CHECK_WRONG_NEXT, XML_CHECK_WRONG_PARENT, XML_CHECK_WRONG_PREV,
    XML_DTD_ATTRIBUTE_DEFAULT, XML_DTD_ATTRIBUTE_REDEFINED, XML_DTD_ATTRIBUTE_VALUE,
    XML_DTD_CONTENT_ERROR, XML_DTD_CONTENT_MODEL, XML_DTD_CONTENT_NOT_DETERMINIST,
    XML_DTD_DIFFERENT_PREFIX, XML_DTD_DUP_TOKEN, XML_DTD_ELEM_DEFAULT_NAMESPACE,
    XML_DTD_ELEM_NAMESPACE, XML_DTD_ELEM_REDEFINED, XML_DTD_EMPTY_NOTATION, XML_DTD_ENTITY_TYPE,
    XML_DTD_ID_FIXED, XML_DTD_ID_REDEFINED, XML_DTD_ID_SUBSET, XML_DTD_INVALID_CHILD,
    XML_DTD_INVALID_DEFAULT, XML_DTD_LOAD_ERROR, XML_DTD_MISSING_ATTRIBUTE, XML_DTD_MIXED_CORRUPT,
    XML_DTD_MULTIPLE_ID, XML_DTD_NOTATION_REDEFINED, XML_DTD_NOTATION_VALUE, XML_DTD_NOT_EMPTY,
    XML_DTD_NOT_PCDATA, XML_DTD_NOT_STANDALONE, XML_DTD_NO_DOC, XML_DTD_NO_DTD,
    XML_DTD_NO_ELEM_NAME, XML_DTD_NO_PREFIX, XML_DTD_NO_ROOT, XML_DTD_ROOT_NAME,
    XML_DTD_STANDALONE_DEFAULTED, XML_DTD_STANDALONE_WHITE_SPACE, XML_DTD_UNKNOWN_ATTRIBUTE,
    XML_DTD_UNKNOWN_ELEM, XML_DTD_UNKNOWN_ENTITY, XML_DTD_UNKNOWN_ID, XML_DTD_UNKNOWN_NOTATION,
    XML_DTD_XMLID_TYPE, XML_DTD_XMLID_VALUE, XML_ERR_ATTLIST_NOT_FINISHED,
    XML_ERR_ATTLIST_NOT_STARTED, XML_ERR_ATTRIBUTE_NOT_FINISHED, XML_ERR_ATTRIBUTE_NOT_STARTED,
    XML_ERR_ATTRIBUTE_REDEFINED, XML_ERR_ATTRIBUTE_WITHOUT_VALUE, XML_ERR_CDATA_NOT_FINISHED,
    XML_ERR_CHARREF_AT_EOF, XML_ERR_CHARREF_IN_DTD, XML_ERR_CHARREF_IN_EPILOG,
    XML_ERR_CHARREF_IN_PROLOG, XML_ERR_COMMENT_NOT_FINISHED, XML_ERR_CONDSEC_INVALID,
    XML_ERR_CONDSEC_INVALID_KEYWORD, XML_ERR_CONDSEC_NOT_FINISHED, XML_ERR_CONDSEC_NOT_STARTED,
    XML_ERR_DOCTYPE_NOT_FINISHED, XML_ERR_DOCUMENT_EMPTY, XML_ERR_DOCUMENT_END,
    XML_ERR_DOCUMENT_START, XML_ERR_ELEMCONTENT_NOT_FINISHED, XML_ERR_ELEMCONTENT_NOT_STARTED,
    XML_ERR_ENCODING_NAME, XML_ERR_ENTITYREF_AT_EOF, XML_ERR_ENTITYREF_IN_DTD,
    XML_ERR_ENTITYREF_IN_EPILOG, XML_ERR_ENTITYREF_IN_PROLOG, XML_ERR_ENTITYREF_NO_NAME,
    XML_ERR_ENTITYREF_SEMICOL_MISSING, XML_ERR_ENTITY_BOUNDARY, XML_ERR_ENTITY_CHAR_ERROR,
    XML_ERR_ENTITY_IS_EXTERNAL, XML_ERR_ENTITY_IS_PARAMETER, XML_ERR_ENTITY_LOOP,
    XML_ERR_ENTITY_NOT_FINISHED, XML_ERR_ENTITY_NOT_STARTED, XML_ERR_ENTITY_PE_INTERNAL,
    XML_ERR_ENTITY_PROCESSING, XML_ERR_EQUAL_REQUIRED, XML_ERR_ERROR, XML_ERR_EXTRA_CONTENT,
    XML_ERR_EXT_ENTITY_STANDALONE, XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_FATAL,
    XML_ERR_GT_REQUIRED, XML_ERR_HYPHEN_IN_COMMENT, XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR,
    XML_ERR_INVALID_CHARREF, XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING,
    XML_ERR_INVALID_HEX_CHARREF, XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED,
    XML_ERR_LITERAL_NOT_STARTED, XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE,
    XML_ERR_LT_REQUIRED, XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING,
    XML_ERR_MIXED_NOT_FINISHED, XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED,
    XML_ERR_NAME_TOO_LONG, XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NONE, XML_ERR_NOTATION_NOT_FINISHED,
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
pub use self::xmlmemory_h::{
    xmlCleanupMemory, xmlFreeFunc, xmlInitMemory, xmlMallocFunc, xmlReallocFunc,
};
use self::xmlschemastypes_h::xmlSchemaCleanupTypes;
pub use self::xmlstring_h::{
    xmlChar, xmlCharStrdup, xmlStrEqual, xmlStrcasecmp, xmlStrcasestr, xmlStrchr, xmlStrdup,
    xmlStrlen, xmlStrncmp, xmlStrndup,
};
use self::xpath_h::xmlXPathInit;
pub use self::HTMLparser_h::{
    htmlCreateMemoryParserCtxt, htmlParserCtxtPtr, C2RustUnnamed_4, HTML_PARSE_COMPACT,
    HTML_PARSE_IGNORE_ENC, HTML_PARSE_NOBLANKS, HTML_PARSE_NODEFDTD, HTML_PARSE_NOERROR,
    HTML_PARSE_NOIMPLIED, HTML_PARSE_NONET, HTML_PARSE_NOWARNING, HTML_PARSE_PEDANTIC,
    HTML_PARSE_RECOVER,
};
use self::SAX2_h::{
    htmlDefaultSAXHandlerInit, xmlDefaultSAXHandlerInit, xmlSAX2EndElement, xmlSAX2EntityDecl,
    xmlSAX2GetEntity, xmlSAX2IgnorableWhitespace, xmlSAX2StartElement,
};
extern "C" {
    #[c2rust::src_loc = "14690:1"]
    pub fn xmlGenericErrorDefaultFunc(
        ctx: *mut std::ffi::c_void,
        msg: *const std::ffi::c_char,
        ...
    );
}
#[c2rust::src_loc = "1086:1"]
pub type xmlDefAttrsPtr = *mut xmlDefAttrs;
#[c2rust::src_loc = "1085:1"]
pub type xmlDefAttrs = _xmlDefAttrs;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1087:8"]
pub struct _xmlDefAttrs {
    pub nbAttrs: std::ffi::c_int,
    pub maxAttrs: std::ffi::c_int,
    pub values: [*const xmlChar; 0],
}
#[c2rust::src_loc = "125:1"]
unsafe extern "C" fn xmlParserEntityCheck(
    mut ctxt: xmlParserCtxtPtr,
    mut size: size_t,
    mut ent: xmlEntityPtr,
    mut replacement: size_t,
) -> std::ffi::c_int {
    let mut consumed: size_t = 0 as size_t;
    if ctxt.is_null() || (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int != 0 {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).lastError.code == XML_ERR_ENTITY_LOOP as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if !ent.is_null()
        && (*ent).etype as std::ffi::c_uint
            != XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int as std::ffi::c_uint
        && !((*ent).content).is_null()
        && (*ent).checked == 0 as std::ffi::c_int
        && (*ctxt).errNo != XML_ERR_ENTITY_LOOP as std::ffi::c_int
    {
        let mut oldnbent: std::ffi::c_ulong = (*ctxt).nbentities;
        let mut rep: *mut xmlChar = 0 as *mut xmlChar;
        (*ent).checked = 1 as std::ffi::c_int;
        (*ctxt).depth += 1;
        (*ctxt).depth;
        rep = xmlStringDecodeEntities(
            ctxt,
            (*ent).content,
            XML_SUBSTITUTE_REF,
            0 as xmlChar,
            0 as xmlChar,
            0 as xmlChar,
        );
        (*ctxt).depth -= 1;
        (*ctxt).depth;
        if rep.is_null() || (*ctxt).errNo == XML_ERR_ENTITY_LOOP as std::ffi::c_int {
            *((*ent).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
        }
        (*ent).checked = ((*ctxt).nbentities)
            .wrapping_sub(oldnbent)
            .wrapping_add(1 as std::ffi::c_ulong)
            .wrapping_mul(2 as std::ffi::c_ulong) as std::ffi::c_int;
        if !rep.is_null() {
            if !(xmlStrchr(rep, '<' as i32 as xmlChar)).is_null() {
                (*ent).checked |= 1 as std::ffi::c_int;
            }
            xmlFree.expect("non-null function pointer")(rep as *mut std::ffi::c_void);
            rep = 0 as *mut xmlChar;
        }
    }
    if replacement != 0 as size_t {
        if replacement < 10000000 as size_t {
            return 0 as std::ffi::c_int;
        }
        if !((*ctxt).input).is_null() {
            consumed = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong) as size_t;
        }
        consumed =
            (consumed as std::ffi::c_ulong).wrapping_add((*ctxt).sizeentities) as size_t as size_t;
        if replacement < (10 as size_t).wrapping_mul(consumed) {
            return 0 as std::ffi::c_int;
        }
    } else if size != 0 as size_t {
        if size < 1000 as size_t {
            return 0 as std::ffi::c_int;
        }
        if !((*ctxt).input).is_null() {
            consumed = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong) as size_t;
        }
        consumed =
            (consumed as std::ffi::c_ulong).wrapping_add((*ctxt).sizeentities) as size_t as size_t;
        if size < (10 as size_t).wrapping_mul(consumed)
            && ((*ctxt).nbentities as size_t).wrapping_mul(3 as size_t)
                < (10 as size_t).wrapping_mul(consumed)
        {
            return 0 as std::ffi::c_int;
        }
    } else if !ent.is_null() {
        size = ((*ent).checked / 2 as std::ffi::c_int) as size_t;
        if !((*ctxt).input).is_null() {
            consumed = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong) as size_t;
        }
        consumed =
            (consumed as std::ffi::c_ulong).wrapping_add((*ctxt).sizeentities) as size_t as size_t;
        if size.wrapping_mul(3 as size_t) < consumed.wrapping_mul(10 as size_t) {
            return 0 as std::ffi::c_int;
        }
    } else if (*ctxt).lastError.code != XML_ERR_UNDECLARED_ENTITY as std::ffi::c_int
        && (*ctxt).lastError.code != XML_WAR_UNDECLARED_ENTITY as std::ffi::c_int
        || (*ctxt).nbentities <= 10000 as std::ffi::c_ulong
    {
        return 0 as std::ffi::c_int;
    }
    xmlFatalErr(ctxt, XML_ERR_ENTITY_LOOP, 0 as *const std::ffi::c_char);
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "242:14"]
pub static mut xmlParserMaxDepth: std::ffi::c_uint = 256 as std::ffi::c_uint;
#[c2rust::src_loc = "260:9"]
pub const XML_PARSER_CHUNK_SIZE: std::ffi::c_int = 100 as std::ffi::c_int;
#[c2rust::src_loc = "266:20"]
static mut xmlW3CPIs: [*const std::ffi::c_char; 3] = [
    b"xml-stylesheet\0" as *const u8 as *const std::ffi::c_char,
    b"xml-model\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "313:1"]
unsafe extern "C" fn xmlErrAttributeDup(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *const xmlChar,
    mut localname: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = XML_ERR_ATTRIBUTE_REDEFINED as std::ffi::c_int;
    }
    if prefix.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            XML_ERR_ATTRIBUTE_REDEFINED as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            localname as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Attribute %s redefined\n\0" as *const u8 as *const std::ffi::c_char,
            localname,
        );
    } else {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            XML_ERR_ATTRIBUTE_REDEFINED as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            prefix as *const std::ffi::c_char,
            localname as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Attribute %s:%s redefined\n\0" as *const u8 as *const std::ffi::c_char,
            prefix,
            localname,
        );
    }
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "349:1"]
unsafe extern "C" fn xmlFatalErr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut info: *const std::ffi::c_char,
) {
    let mut errmsg: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    match error as std::ffi::c_uint {
        6 => {
            errmsg =
                b"CharRef: invalid hexadecimal value\0" as *const u8 as *const std::ffi::c_char;
        }
        7 => {
            errmsg = b"CharRef: invalid decimal value\0" as *const u8 as *const std::ffi::c_char;
        }
        8 => {
            errmsg = b"CharRef: invalid value\0" as *const u8 as *const std::ffi::c_char;
        }
        1 => {
            errmsg = b"internal error\0" as *const u8 as *const std::ffi::c_char;
        }
        18 => {
            errmsg = b"PEReference at end of document\0" as *const u8 as *const std::ffi::c_char;
        }
        19 => {
            errmsg = b"PEReference in prolog\0" as *const u8 as *const std::ffi::c_char;
        }
        20 => {
            errmsg = b"PEReference in epilog\0" as *const u8 as *const std::ffi::c_char;
        }
        24 => {
            errmsg = b"PEReference: no name\0" as *const u8 as *const std::ffi::c_char;
        }
        25 => {
            errmsg = b"PEReference: expecting ';'\0" as *const u8 as *const std::ffi::c_char;
        }
        89 => {
            errmsg = b"Detected an entity reference loop\0" as *const u8 as *const std::ffi::c_char;
        }
        36 => {
            errmsg = b"EntityValue: \" or ' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        88 => {
            errmsg = b"PEReferences forbidden in internal subset\0" as *const u8
                as *const std::ffi::c_char;
        }
        37 => {
            errmsg = b"EntityValue: \" or ' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        39 => {
            errmsg = b"AttValue: \" or ' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        38 => {
            errmsg = b"Unescaped '<' not allowed in attributes values\0" as *const u8
                as *const std::ffi::c_char;
        }
        43 => {
            errmsg = b"SystemLiteral \" or ' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        44 => {
            errmsg = b"Unfinished System or Public ID \" or ' expected\0" as *const u8
                as *const std::ffi::c_char;
        }
        62 => {
            errmsg =
                b"Sequence ']]>' not allowed in content\0" as *const u8 as *const std::ffi::c_char;
        }
        70 => {
            errmsg =
                b"SYSTEM or PUBLIC, the URI is missing\0" as *const u8 as *const std::ffi::c_char;
        }
        71 => {
            errmsg = b"PUBLIC, the Public Identifier is missing\0" as *const u8
                as *const std::ffi::c_char;
        }
        80 => {
            errmsg = b"Comment must not contain '--' (double-hyphen)\0" as *const u8
                as *const std::ffi::c_char;
        }
        46 => {
            errmsg = b"xmlParsePI : no target name\0" as *const u8 as *const std::ffi::c_char;
        }
        64 => {
            errmsg = b"Invalid PI name\0" as *const u8 as *const std::ffi::c_char;
        }
        48 => {
            errmsg = b"NOTATION: Name expected here\0" as *const u8 as *const std::ffi::c_char;
        }
        49 => {
            errmsg = b"'>' required to close NOTATION declaration\0" as *const u8
                as *const std::ffi::c_char;
        }
        84 => {
            errmsg = b"Entity value required\0" as *const u8 as *const std::ffi::c_char;
        }
        92 => {
            errmsg = b"Fragment not allowed\0" as *const u8 as *const std::ffi::c_char;
        }
        50 => {
            errmsg = b"'(' required to start ATTLIST enumeration\0" as *const u8
                as *const std::ffi::c_char;
        }
        67 => {
            errmsg = b"NmToken expected in ATTLIST enumeration\0" as *const u8
                as *const std::ffi::c_char;
        }
        51 => {
            errmsg = b"')' required to finish ATTLIST enumeration\0" as *const u8
                as *const std::ffi::c_char;
        }
        52 => {
            errmsg = b"MixedContentDecl : '|' or ')*' expected\0" as *const u8
                as *const std::ffi::c_char;
        }
        69 => {
            errmsg =
                b"MixedContentDecl : '#PCDATA' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        54 => {
            errmsg =
                b"ContentDecl : Name or '(' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        55 => {
            errmsg =
                b"ContentDecl : ',' '|' or ')' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        21 => {
            errmsg = b"PEReference: forbidden within markup decl in internal subset\0" as *const u8
                as *const std::ffi::c_char;
        }
        73 => {
            errmsg = b"expected '>'\0" as *const u8 as *const std::ffi::c_char;
        }
        83 => {
            errmsg =
                b"XML conditional section '[' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        60 => {
            errmsg =
                b"Content error in the external subset\0" as *const u8 as *const std::ffi::c_char;
        }
        95 => {
            errmsg = b"conditional section INCLUDE or IGNORE keyword expected\0" as *const u8
                as *const std::ffi::c_char;
        }
        59 => {
            errmsg =
                b"XML conditional section not closed\0" as *const u8 as *const std::ffi::c_char;
        }
        56 => {
            errmsg = b"Text declaration '<?xml' required\0" as *const u8 as *const std::ffi::c_char;
        }
        57 => {
            errmsg =
                b"parsing XML declaration: '?>' expected\0" as *const u8 as *const std::ffi::c_char;
        }
        82 => {
            errmsg = b"external parsed entities cannot be standalone\0" as *const u8
                as *const std::ffi::c_char;
        }
        23 => {
            errmsg = b"EntityRef: expecting ';'\0" as *const u8 as *const std::ffi::c_char;
        }
        61 => {
            errmsg = b"DOCTYPE improperly terminated\0" as *const u8 as *const std::ffi::c_char;
        }
        74 => {
            errmsg = b"EndTag: '</' not found\0" as *const u8 as *const std::ffi::c_char;
        }
        75 => {
            errmsg = b"expected '='\0" as *const u8 as *const std::ffi::c_char;
        }
        34 => {
            errmsg =
                b"String not closed expecting \" or '\0" as *const u8 as *const std::ffi::c_char;
        }
        33 => {
            errmsg =
                b"String not started expecting ' or \"\0" as *const u8 as *const std::ffi::c_char;
        }
        79 => {
            errmsg = b"Invalid XML encoding name\0" as *const u8 as *const std::ffi::c_char;
        }
        78 => {
            errmsg =
                b"standalone accepts only 'yes' or 'no'\0" as *const u8 as *const std::ffi::c_char;
        }
        4 => {
            errmsg = b"Document is empty\0" as *const u8 as *const std::ffi::c_char;
        }
        5 => {
            errmsg = b"Extra content at the end of the document\0" as *const u8
                as *const std::ffi::c_char;
        }
        85 => {
            errmsg = b"chunk is not well balanced\0" as *const u8 as *const std::ffi::c_char;
        }
        86 => {
            errmsg = b"extra content at the end of well balanced chunk\0" as *const u8
                as *const std::ffi::c_char;
        }
        96 => {
            errmsg = b"Malformed declaration expecting version\0" as *const u8
                as *const std::ffi::c_char;
        }
        110 => {
            errmsg = b"Name too long use XML_PARSE_HUGE option\0" as *const u8
                as *const std::ffi::c_char;
        }
        _ => {
            errmsg = b"Unregistered error message\0" as *const u8 as *const std::ffi::c_char;
        }
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    if info.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            info,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            errmsg,
        );
    } else {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            info,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"%s: %s\n\0" as *const u8 as *const std::ffi::c_char,
            errmsg,
            info,
        );
    }
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "565:1"]
unsafe extern "C" fn xmlFatalErrMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_FATAL,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        msg,
    );
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "593:1"]
unsafe extern "C" fn xmlWarningMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc = None;
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() && !((*ctxt).sax).is_null() && (*(*ctxt).sax).initialized == XML_SAX2_MAGIC {
        schannel = (*(*ctxt).sax).serror;
    }
    if !ctxt.is_null() {
        __xmlRaiseError(
            schannel,
            if !((*ctxt).sax).is_null() {
                (*(*ctxt).sax).warning as xmlGenericErrorFunc
            } else {
                None
            },
            (*ctxt).userData,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_WARNING,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
        );
    } else {
        __xmlRaiseError(
            schannel,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_WARNING,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "631:1"]
unsafe extern "C" fn xmlValidityError(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc = None;
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
        if !((*ctxt).sax).is_null() && (*(*ctxt).sax).initialized == XML_SAX2_MAGIC {
            schannel = (*(*ctxt).sax).serror;
        }
    }
    if !ctxt.is_null() {
        __xmlRaiseError(
            schannel,
            (*ctxt).vctxt.error as xmlGenericErrorFunc,
            (*ctxt).vctxt.userData,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_DTD as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_ERROR,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
        );
        (*ctxt).valid = 0 as std::ffi::c_int;
    } else {
        __xmlRaiseError(
            schannel,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_DTD as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_ERROR,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1 as *const std::ffi::c_char,
            str2 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "671:1"]
unsafe extern "C" fn xmlFatalErrMsgInt(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut val: std::ffi::c_int,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_FATAL,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        val,
        0 as std::ffi::c_int,
        msg,
        val,
    );
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "701:1"]
unsafe extern "C" fn xmlFatalErrMsgStrIntStr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut val: std::ffi::c_int,
    mut str2: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_FATAL,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        str2 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        val,
        0 as std::ffi::c_int,
        msg,
        str1,
        val,
        str2,
    );
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "731:1"]
unsafe extern "C" fn xmlFatalErrMsgStr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut val: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_FATAL,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        val as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        val,
    );
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "760:1"]
unsafe extern "C" fn xmlErrMsgStr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut val: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_ERROR,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        val as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        val,
    );
}
#[c2rust::src_loc = "785:1"]
unsafe extern "C" fn xmlNsErr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut info1: *const xmlChar,
    mut info2: *const xmlChar,
    mut info3: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_NAMESPACE as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_ERROR,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        info1 as *const std::ffi::c_char,
        info2 as *const std::ffi::c_char,
        info3 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        info1,
        info2,
        info3,
    );
    if !ctxt.is_null() {
        (*ctxt).nsWellFormed = 0 as std::ffi::c_int;
    }
}
#[c2rust::src_loc = "814:1"]
unsafe extern "C" fn xmlNsWarn(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut info1: *const xmlChar,
    mut info2: *const xmlChar,
    mut info3: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_NAMESPACE as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_WARNING,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        info1 as *const std::ffi::c_char,
        info2 as *const std::ffi::c_char,
        info3 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        info1,
        info2,
        info3,
    );
}
#[no_mangle]
#[c2rust::src_loc = "845:1"]
pub unsafe extern "C" fn xmlHasFeature(mut feature: xmlFeature) -> std::ffi::c_int {
    match feature as std::ffi::c_uint {
        1 => return 1 as std::ffi::c_int,
        2 => return 1 as std::ffi::c_int,
        3 => return 1 as std::ffi::c_int,
        4 => return 1 as std::ffi::c_int,
        5 => return 1 as std::ffi::c_int,
        6 => return 1 as std::ffi::c_int,
        7 => return 1 as std::ffi::c_int,
        8 => return 1 as std::ffi::c_int,
        9 => return 1 as std::ffi::c_int,
        10 => return 1 as std::ffi::c_int,
        11 => return 1 as std::ffi::c_int,
        12 => return 1 as std::ffi::c_int,
        13 => return 1 as std::ffi::c_int,
        14 => return 1 as std::ffi::c_int,
        15 => return 1 as std::ffi::c_int,
        16 => return 1 as std::ffi::c_int,
        17 => return 1 as std::ffi::c_int,
        18 => return 1 as std::ffi::c_int,
        19 => return 1 as std::ffi::c_int,
        20 => return 1 as std::ffi::c_int,
        21 => return 1 as std::ffi::c_int,
        22 => return 1 as std::ffi::c_int,
        23 => return 1 as std::ffi::c_int,
        24 => return 1 as std::ffi::c_int,
        25 => return 1 as std::ffi::c_int,
        26 => return 1 as std::ffi::c_int,
        27 => return 1 as std::ffi::c_int,
        28 => return 1 as std::ffi::c_int,
        29 => return 0 as std::ffi::c_int,
        30 => return 0 as std::ffi::c_int,
        31 => return 1 as std::ffi::c_int,
        33 => return 1 as std::ffi::c_int,
        32 => return 0 as std::ffi::c_int,
        _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1065:1"]
unsafe extern "C" fn xmlDetectSAX2(mut ctxt: xmlParserCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).sax).is_null()
        && (*(*ctxt).sax).initialized == XML_SAX2_MAGIC
        && (((*(*ctxt).sax).startElementNs).is_some() || ((*(*ctxt).sax).endElementNs).is_some())
    {
        (*ctxt).sax2 = 1 as std::ffi::c_int;
    }
    (*ctxt).str_xml = xmlDictLookup(
        (*ctxt).dict,
        b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        3 as std::ffi::c_int,
    );
    (*ctxt).str_xmlns = xmlDictLookup(
        (*ctxt).dict,
        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        5 as std::ffi::c_int,
    );
    (*ctxt).str_xml_ns = xmlDictLookup(
        (*ctxt).dict,
        b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        36 as std::ffi::c_int,
    );
    if ((*ctxt).str_xml).is_null()
        || ((*ctxt).str_xmlns).is_null()
        || ((*ctxt).str_xml_ns).is_null()
    {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
    }
}
#[c2rust::src_loc = "1115:1"]
unsafe extern "C" fn xmlAttrNormalizeSpace(
    mut src: *const xmlChar,
    mut dst: *mut xmlChar,
) -> *mut xmlChar {
    if src.is_null() || dst.is_null() {
        return 0 as *mut xmlChar;
    }
    while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
        src = src.offset(1);
        src;
    }
    while *src as std::ffi::c_int != 0 as std::ffi::c_int {
        if *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
            while *src as std::ffi::c_int == 0x20 as std::ffi::c_int {
                src = src.offset(1);
                src;
            }
            if *src as std::ffi::c_int != 0 as std::ffi::c_int {
                let fresh0 = dst;
                dst = dst.offset(1);
                *fresh0 = 0x20 as xmlChar;
            }
        } else {
            let fresh1 = src;
            src = src.offset(1);
            let fresh2 = dst;
            dst = dst.offset(1);
            *fresh2 = *fresh1;
        }
    }
    *dst = 0 as xmlChar;
    if dst == src as *mut xmlChar {
        return 0 as *mut xmlChar;
    }
    return dst;
}
#[c2rust::src_loc = "1148:1"]
unsafe extern "C" fn xmlAttrNormalizeSpace2(
    mut ctxt: xmlParserCtxtPtr,
    mut src: *mut xmlChar,
    mut len: *mut std::ffi::c_int,
) -> *const xmlChar {
    let mut i: std::ffi::c_int = 0;
    let mut remove_head: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut need_realloc: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() || src.is_null() || len.is_null() {
        return 0 as *const xmlChar;
    }
    i = *len;
    if i <= 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    cur = src;
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int {
        cur = cur.offset(1);
        cur;
        remove_head += 1;
        remove_head;
    }
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int {
            cur = cur.offset(1);
            cur;
            if !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || *cur as std::ffi::c_int == 0 as std::ffi::c_int)
            {
                continue;
            }
            need_realloc = 1 as std::ffi::c_int;
            break;
        } else {
            cur = cur.offset(1);
            cur;
        }
    }
    if need_realloc != 0 {
        let mut ret: *mut xmlChar = 0 as *mut xmlChar;
        ret = xmlStrndup(
            src.offset(remove_head as isize),
            i - remove_head + 1 as std::ffi::c_int,
        );
        if ret.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return 0 as *const xmlChar;
        }
        xmlAttrNormalizeSpace(ret, ret);
        *len = strlen(ret as *const std::ffi::c_char) as std::ffi::c_int;
        return ret;
    } else if remove_head != 0 {
        *len -= remove_head;
        memmove(
            src as *mut std::ffi::c_void,
            src.offset(remove_head as isize) as *const std::ffi::c_void,
            (1 as std::ffi::c_int + *len) as size_t,
        );
        return src;
    }
    return 0 as *const xmlChar;
}
#[c2rust::src_loc = "1205:1"]
unsafe extern "C" fn xmlAddDefAttrs(
    mut ctxt: xmlParserCtxtPtr,
    mut fullname: *const xmlChar,
    mut fullattr: *const xmlChar,
    mut value: *const xmlChar,
) {
    let mut current_block: u64;
    let mut defaults: xmlDefAttrsPtr = 0 as *mut xmlDefAttrs;
    let mut len: std::ffi::c_int = 0;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut prefix: *const xmlChar = 0 as *const xmlChar;
    if !((*ctxt).attsSpecial).is_null() {
        if !(xmlHashLookup2((*ctxt).attsSpecial, fullname, fullattr)).is_null() {
            return;
        }
    }
    if ((*ctxt).attsDefault).is_null() {
        (*ctxt).attsDefault = xmlHashCreateDict(10 as std::ffi::c_int, (*ctxt).dict);
        if ((*ctxt).attsDefault).is_null() {
            current_block = 10658406005591286941;
        } else {
            current_block = 7815301370352969686;
        }
    } else {
        current_block = 7815301370352969686;
    }
    match current_block {
        7815301370352969686 => {
            name = xmlSplitQName3(fullname, &mut len);
            if name.is_null() {
                name = xmlDictLookup((*ctxt).dict, fullname, -(1 as std::ffi::c_int));
                prefix = 0 as *const xmlChar;
            } else {
                name = xmlDictLookup((*ctxt).dict, name, -(1 as std::ffi::c_int));
                prefix = xmlDictLookup((*ctxt).dict, fullname, len);
            }
            defaults = xmlHashLookup2((*ctxt).attsDefault, name, prefix) as xmlDefAttrsPtr;
            if defaults.is_null() {
                defaults = xmlMalloc.expect("non-null function pointer")(
                    (::core::mem::size_of::<xmlDefAttrs>() as size_t).wrapping_add(
                        ((4 as std::ffi::c_int * 5 as std::ffi::c_int) as size_t)
                            .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
                    ),
                ) as xmlDefAttrsPtr;
                if defaults.is_null() {
                    current_block = 10658406005591286941;
                } else {
                    (*defaults).nbAttrs = 0 as std::ffi::c_int;
                    (*defaults).maxAttrs = 4 as std::ffi::c_int;
                    if xmlHashUpdateEntry2(
                        (*ctxt).attsDefault,
                        name,
                        prefix,
                        defaults as *mut std::ffi::c_void,
                        None,
                    ) < 0 as std::ffi::c_int
                    {
                        xmlFree.expect("non-null function pointer")(
                            defaults as *mut std::ffi::c_void,
                        );
                        current_block = 10658406005591286941;
                    } else {
                        current_block = 15125582407903384992;
                    }
                }
            } else if (*defaults).nbAttrs >= (*defaults).maxAttrs {
                let mut temp: xmlDefAttrsPtr = 0 as *mut xmlDefAttrs;
                temp = xmlRealloc.expect("non-null function pointer")(
                    defaults as *mut std::ffi::c_void,
                    (::core::mem::size_of::<xmlDefAttrs>() as size_t).wrapping_add(
                        ((2 as std::ffi::c_int * (*defaults).maxAttrs * 5 as std::ffi::c_int)
                            as size_t)
                            .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
                    ),
                ) as xmlDefAttrsPtr;
                if temp.is_null() {
                    current_block = 10658406005591286941;
                } else {
                    defaults = temp;
                    (*defaults).maxAttrs *= 2 as std::ffi::c_int;
                    if xmlHashUpdateEntry2(
                        (*ctxt).attsDefault,
                        name,
                        prefix,
                        defaults as *mut std::ffi::c_void,
                        None,
                    ) < 0 as std::ffi::c_int
                    {
                        xmlFree.expect("non-null function pointer")(
                            defaults as *mut std::ffi::c_void,
                        );
                        current_block = 10658406005591286941;
                    } else {
                        current_block = 15125582407903384992;
                    }
                }
            } else {
                current_block = 15125582407903384992;
            }
            match current_block {
                10658406005591286941 => {}
                _ => {
                    name = xmlSplitQName3(fullattr, &mut len);
                    if name.is_null() {
                        name = xmlDictLookup((*ctxt).dict, fullattr, -(1 as std::ffi::c_int));
                        prefix = 0 as *const xmlChar;
                    } else {
                        name = xmlDictLookup((*ctxt).dict, name, -(1 as std::ffi::c_int));
                        prefix = xmlDictLookup((*ctxt).dict, fullattr, len);
                    }
                    let ref mut fresh3 = *((*defaults).values)
                        .as_mut_ptr()
                        .offset((5 as std::ffi::c_int * (*defaults).nbAttrs) as isize);
                    *fresh3 = name;
                    let ref mut fresh4 = *((*defaults).values).as_mut_ptr().offset(
                        (5 as std::ffi::c_int * (*defaults).nbAttrs + 1 as std::ffi::c_int)
                            as isize,
                    );
                    *fresh4 = prefix;
                    len = xmlStrlen(value);
                    value = xmlDictLookup((*ctxt).dict, value, len);
                    let ref mut fresh5 = *((*defaults).values).as_mut_ptr().offset(
                        (5 as std::ffi::c_int * (*defaults).nbAttrs + 2 as std::ffi::c_int)
                            as isize,
                    );
                    *fresh5 = value;
                    let ref mut fresh6 = *((*defaults).values).as_mut_ptr().offset(
                        (5 as std::ffi::c_int * (*defaults).nbAttrs + 3 as std::ffi::c_int)
                            as isize,
                    );
                    *fresh6 = value.offset(len as isize);
                    if (*ctxt).external != 0 {
                        let ref mut fresh7 = *((*defaults).values).as_mut_ptr().offset(
                            (5 as std::ffi::c_int * (*defaults).nbAttrs + 4 as std::ffi::c_int)
                                as isize,
                        );
                        *fresh7 =
                            b"external\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
                    } else {
                        let ref mut fresh8 = *((*defaults).values).as_mut_ptr().offset(
                            (5 as std::ffi::c_int * (*defaults).nbAttrs + 4 as std::ffi::c_int)
                                as isize,
                        );
                        *fresh8 = 0 as *const xmlChar;
                    }
                    (*defaults).nbAttrs += 1;
                    (*defaults).nbAttrs;
                    return;
                }
            }
        }
        _ => {}
    }
    xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "1316:1"]
unsafe extern "C" fn xmlAddSpecialAttr(
    mut ctxt: xmlParserCtxtPtr,
    mut fullname: *const xmlChar,
    mut fullattr: *const xmlChar,
    mut type_0: std::ffi::c_int,
) {
    if ((*ctxt).attsSpecial).is_null() {
        (*ctxt).attsSpecial = xmlHashCreateDict(10 as std::ffi::c_int, (*ctxt).dict);
        if ((*ctxt).attsSpecial).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return;
        }
    }
    if !(xmlHashLookup2((*ctxt).attsSpecial, fullname, fullattr)).is_null() {
        return;
    }
    xmlHashAddEntry2(
        (*ctxt).attsSpecial,
        fullname,
        fullattr,
        type_0 as ptrdiff_t as *mut std::ffi::c_void,
    );
}
#[c2rust::src_loc = "1345:1"]
unsafe extern "C" fn xmlCleanSpecialAttrCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut fullattr: *const xmlChar,
    mut unused: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = data as xmlParserCtxtPtr;
    if payload as ptrdiff_t == XML_ATTRIBUTE_CDATA as std::ffi::c_int as ptrdiff_t {
        xmlHashRemoveEntry2((*ctxt).attsSpecial, fullname, fullattr, None);
    }
}
#[c2rust::src_loc = "1364:1"]
unsafe extern "C" fn xmlCleanSpecialAttr(mut ctxt: xmlParserCtxtPtr) {
    if ((*ctxt).attsSpecial).is_null() {
        return;
    }
    xmlHashScanFull(
        (*ctxt).attsSpecial,
        Some(
            xmlCleanSpecialAttrCallback
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    if xmlHashSize((*ctxt).attsSpecial) == 0 as std::ffi::c_int {
        xmlHashFree((*ctxt).attsSpecial, None);
        (*ctxt).attsSpecial = 0 as xmlHashTablePtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "1437:1"]
pub unsafe extern "C" fn xmlCheckLanguageID(mut lang: *const xmlChar) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut cur: *const xmlChar = lang;
    let mut nxt: *const xmlChar = 0 as *const xmlChar;
    if cur.is_null() {
        return 0 as std::ffi::c_int;
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'i' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'I' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'X' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
    {
        cur = cur.offset(2 as std::ffi::c_int as isize);
        while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
            && *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'Z' as i32
            || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                && *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'z' as i32
        {
            cur = cur.offset(1);
            cur;
        }
        return (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int) as std::ffi::c_int;
    }
    nxt = cur;
    while *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
        && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'Z' as i32
        || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
            && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'z' as i32
    {
        nxt = nxt.offset(1);
        nxt;
    }
    if nxt.offset_from(cur) as std::ffi::c_long >= 4 as std::ffi::c_long {
        if nxt.offset_from(cur) as std::ffi::c_long > 8 as std::ffi::c_long
            || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 0 as std::ffi::c_int
        {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    if (nxt.offset_from(cur) as std::ffi::c_long) < 2 as std::ffi::c_long {
        return 0 as std::ffi::c_int;
    }
    if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32 {
        return 0 as std::ffi::c_int;
    }
    nxt = nxt.offset(1);
    nxt;
    cur = nxt;
    if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
        && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
    {
        current_block = 9523896000404693490;
    } else {
        while *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
            && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'Z' as i32
            || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'z' as i32
        {
            nxt = nxt.offset(1);
            nxt;
        }
        if nxt.offset_from(cur) as std::ffi::c_long == 4 as std::ffi::c_long {
            current_block = 5242635592165963830;
        } else if nxt.offset_from(cur) as std::ffi::c_long == 2 as std::ffi::c_long {
            current_block = 16411071977452291225;
        } else if nxt.offset_from(cur) as std::ffi::c_long >= 5 as std::ffi::c_long
            && nxt.offset_from(cur) as std::ffi::c_long <= 8 as std::ffi::c_long
        {
            current_block = 13543342150322293376;
        } else {
            if nxt.offset_from(cur) as std::ffi::c_long != 3 as std::ffi::c_long {
                return 0 as std::ffi::c_int;
            }
            if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            }
            if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32 {
                return 0 as std::ffi::c_int;
            }
            nxt = nxt.offset(1);
            nxt;
            cur = nxt;
            if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
            {
                current_block = 9523896000404693490;
            } else {
                while *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                    && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'Z' as i32
                    || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                        && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            <= 'z' as i32
                {
                    nxt = nxt.offset(1);
                    nxt;
                }
                if nxt.offset_from(cur) as std::ffi::c_long == 2 as std::ffi::c_long {
                    current_block = 16411071977452291225;
                } else if nxt.offset_from(cur) as std::ffi::c_long >= 5 as std::ffi::c_long
                    && nxt.offset_from(cur) as std::ffi::c_long <= 8 as std::ffi::c_long
                {
                    current_block = 13543342150322293376;
                } else {
                    if nxt.offset_from(cur) as std::ffi::c_long != 4 as std::ffi::c_long {
                        return 0 as std::ffi::c_int;
                    }
                    current_block = 5242635592165963830;
                }
            }
        }
        match current_block {
            16411071977452291225 => {}
            13543342150322293376 => {}
            9523896000404693490 => {}
            _ => {
                if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
                {
                    return 1 as std::ffi::c_int;
                }
                if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32 {
                    return 0 as std::ffi::c_int;
                }
                nxt = nxt.offset(1);
                nxt;
                cur = nxt;
                if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                    && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                {
                    current_block = 9523896000404693490;
                } else {
                    while *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        >= 'A' as i32
                        && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            <= 'Z' as i32
                        || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= 'a' as i32
                            && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= 'z' as i32
                    {
                        nxt = nxt.offset(1);
                        nxt;
                    }
                    if nxt.offset_from(cur) as std::ffi::c_long >= 5 as std::ffi::c_long
                        && nxt.offset_from(cur) as std::ffi::c_long <= 8 as std::ffi::c_long
                    {
                        current_block = 13543342150322293376;
                    } else {
                        if nxt.offset_from(cur) as std::ffi::c_long != 2 as std::ffi::c_long {
                            return 0 as std::ffi::c_int;
                        }
                        current_block = 16411071977452291225;
                    }
                }
            }
        }
    }
    match current_block {
        9523896000404693490 => {
            if *nxt.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                && *nxt.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32
                && (*nxt.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int >= '0' as i32
                    && *nxt.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int <= '9' as i32)
            {
                nxt = nxt.offset(3 as std::ffi::c_int as isize);
            } else {
                return 0 as std::ffi::c_int;
            }
            current_block = 16411071977452291225;
        }
        _ => {}
    }
    match current_block {
        16411071977452291225 => {
            if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            }
            if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32 {
                return 0 as std::ffi::c_int;
            }
            nxt = nxt.offset(1);
            nxt;
            cur = nxt;
            while *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'A' as i32
                && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'Z' as i32
                || *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int >= 'a' as i32
                    && *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int <= 'z' as i32
            {
                nxt = nxt.offset(1);
                nxt;
            }
            if (nxt.offset_from(cur) as std::ffi::c_long) < 5 as std::ffi::c_long
                || nxt.offset_from(cur) as std::ffi::c_long > 8 as std::ffi::c_long
            {
                return 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if *nxt.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32 {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1594:1"]
unsafe extern "C" fn nsPush(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *const xmlChar,
    mut URL: *const xmlChar,
) -> std::ffi::c_int {
    if (*ctxt).options & XML_PARSE_NSCLEAN as std::ffi::c_int != 0 {
        let mut i: std::ffi::c_int = 0;
        i = (*ctxt).nsNr - 2 as std::ffi::c_int;
        while i >= 0 as std::ffi::c_int {
            if *((*ctxt).nsTab).offset(i as isize) == prefix {
                if *((*ctxt).nsTab).offset((i + 1 as std::ffi::c_int) as isize) == URL {
                    return -(2 as std::ffi::c_int);
                }
                break;
            } else {
                i -= 2 as std::ffi::c_int;
            }
        }
    }
    if (*ctxt).nsMax == 0 as std::ffi::c_int || ((*ctxt).nsTab).is_null() {
        (*ctxt).nsMax = 10 as std::ffi::c_int;
        (*ctxt).nsNr = 0 as std::ffi::c_int;
        (*ctxt).nsTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).nsMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if ((*ctxt).nsTab).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            (*ctxt).nsMax = 0 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
    } else if (*ctxt).nsNr >= (*ctxt).nsMax {
        let mut tmp: *mut *const xmlChar = 0 as *mut *const xmlChar;
        (*ctxt).nsMax *= 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nsTab as *mut std::ffi::c_char as *mut std::ffi::c_void,
            ((*ctxt).nsMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if tmp.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            (*ctxt).nsMax /= 2 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).nsTab = tmp;
    }
    let fresh9 = (*ctxt).nsNr;
    (*ctxt).nsNr = (*ctxt).nsNr + 1;
    let ref mut fresh10 = *((*ctxt).nsTab).offset(fresh9 as isize);
    *fresh10 = prefix;
    let fresh11 = (*ctxt).nsNr;
    (*ctxt).nsNr = (*ctxt).nsNr + 1;
    let ref mut fresh12 = *((*ctxt).nsTab).offset(fresh11 as isize);
    *fresh12 = URL;
    return (*ctxt).nsNr;
}
#[c2rust::src_loc = "1644:1"]
unsafe extern "C" fn nsPop(mut ctxt: xmlParserCtxtPtr, mut nr: std::ffi::c_int) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if ((*ctxt).nsTab).is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).nsNr < nr {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Pbm popping %d NS\n\0" as *const u8 as *const std::ffi::c_char,
            nr,
        );
        nr = (*ctxt).nsNr;
    }
    if (*ctxt).nsNr <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_int;
    while i < nr {
        (*ctxt).nsNr -= 1;
        (*ctxt).nsNr;
        let ref mut fresh13 = *((*ctxt).nsTab).offset((*ctxt).nsNr as isize);
        *fresh13 = 0 as *const xmlChar;
        i += 1;
        i;
    }
    return nr;
}
#[c2rust::src_loc = "1665:1"]
unsafe extern "C" fn xmlCtxtGrowAttrs(
    mut ctxt: xmlParserCtxtPtr,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut atts: *mut *const xmlChar = 0 as *mut *const xmlChar;
    let mut attallocs: *mut std::ffi::c_int = 0 as *mut std::ffi::c_int;
    let mut maxatts: std::ffi::c_int = 0;
    if ((*ctxt).atts).is_null() {
        maxatts = 55 as std::ffi::c_int;
        atts = xmlMalloc.expect("non-null function pointer")(
            (maxatts as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if atts.is_null() {
            current_block = 15770035551338735843;
        } else {
            (*ctxt).atts = atts;
            attallocs = xmlMalloc.expect("non-null function pointer")(
                ((maxatts / 5 as std::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
            ) as *mut std::ffi::c_int;
            if attallocs.is_null() {
                current_block = 15770035551338735843;
            } else {
                (*ctxt).attallocs = attallocs;
                (*ctxt).maxatts = maxatts;
                current_block = 7976072742316086414;
            }
        }
    } else if nr + 5 as std::ffi::c_int > (*ctxt).maxatts {
        maxatts = (nr + 5 as std::ffi::c_int) * 2 as std::ffi::c_int;
        atts = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).atts as *mut std::ffi::c_void,
            (maxatts as size_t).wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if atts.is_null() {
            current_block = 15770035551338735843;
        } else {
            (*ctxt).atts = atts;
            attallocs = xmlRealloc.expect("non-null function pointer")(
                (*ctxt).attallocs as *mut std::ffi::c_void,
                ((maxatts / 5 as std::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
            ) as *mut std::ffi::c_int;
            if attallocs.is_null() {
                current_block = 15770035551338735843;
            } else {
                (*ctxt).attallocs = attallocs;
                (*ctxt).maxatts = maxatts;
                current_block = 7976072742316086414;
            }
        }
    } else {
        current_block = 7976072742316086414;
    }
    match current_block {
        7976072742316086414 => return (*ctxt).maxatts,
        _ => {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "1708:1"]
pub unsafe extern "C" fn inputPush(
    mut ctxt: xmlParserCtxtPtr,
    mut value: xmlParserInputPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).inputNr >= (*ctxt).inputMax {
        (*ctxt).inputMax *= 2 as std::ffi::c_int;
        (*ctxt).inputTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).inputTab as *mut std::ffi::c_void,
            ((*ctxt).inputMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlParserInputPtr>() as size_t),
        ) as *mut xmlParserInputPtr;
        if ((*ctxt).inputTab).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            xmlFreeInputStream(value);
            (*ctxt).inputMax /= 2 as std::ffi::c_int;
            value = 0 as xmlParserInputPtr;
            return -(1 as std::ffi::c_int);
        }
    }
    let ref mut fresh14 = *((*ctxt).inputTab).offset((*ctxt).inputNr as isize);
    *fresh14 = value;
    (*ctxt).input = value;
    let fresh15 = (*ctxt).inputNr;
    (*ctxt).inputNr = (*ctxt).inputNr + 1;
    return fresh15;
}
#[no_mangle]
#[c2rust::src_loc = "1739:1"]
pub unsafe extern "C" fn inputPop(mut ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr {
    let mut ret: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ctxt.is_null() {
        return 0 as xmlParserInputPtr;
    }
    if (*ctxt).inputNr <= 0 as std::ffi::c_int {
        return 0 as xmlParserInputPtr;
    }
    (*ctxt).inputNr -= 1;
    (*ctxt).inputNr;
    if (*ctxt).inputNr > 0 as std::ffi::c_int {
        (*ctxt).input =
            *((*ctxt).inputTab).offset(((*ctxt).inputNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).input = 0 as xmlParserInputPtr;
    }
    ret = *((*ctxt).inputTab).offset((*ctxt).inputNr as isize);
    let ref mut fresh16 = *((*ctxt).inputTab).offset((*ctxt).inputNr as isize);
    *fresh16 = 0 as xmlParserInputPtr;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1766:1"]
pub unsafe extern "C" fn nodePush(
    mut ctxt: xmlParserCtxtPtr,
    mut value: xmlNodePtr,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).nodeNr >= (*ctxt).nodeMax {
        let mut tmp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nodeTab as *mut std::ffi::c_void,
            (((*ctxt).nodeMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if tmp.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).nodeTab = tmp;
        (*ctxt).nodeMax *= 2 as std::ffi::c_int;
    }
    if (*ctxt).nodeNr as std::ffi::c_uint > xmlParserMaxDepth
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"Excessive depth in document: %d use XML_PARSE_HUGE option\n\0" as *const u8
                as *const std::ffi::c_char,
            xmlParserMaxDepth as std::ffi::c_int,
        );
        xmlHaltParser(ctxt);
        return -(1 as std::ffi::c_int);
    }
    let ref mut fresh17 = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    *fresh17 = value;
    (*ctxt).node = value;
    let fresh18 = (*ctxt).nodeNr;
    (*ctxt).nodeNr = (*ctxt).nodeNr + 1;
    return fresh18;
}
#[no_mangle]
#[c2rust::src_loc = "1804:1"]
pub unsafe extern "C" fn nodePop(mut ctxt: xmlParserCtxtPtr) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if ctxt.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*ctxt).nodeNr <= 0 as std::ffi::c_int {
        return 0 as xmlNodePtr;
    }
    (*ctxt).nodeNr -= 1;
    (*ctxt).nodeNr;
    if (*ctxt).nodeNr > 0 as std::ffi::c_int {
        (*ctxt).node = *((*ctxt).nodeTab).offset(((*ctxt).nodeNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).node = 0 as xmlNodePtr;
    }
    ret = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    let ref mut fresh19 = *((*ctxt).nodeTab).offset((*ctxt).nodeNr as isize);
    *fresh19 = 0 as xmlNodePtr;
    return ret;
}
#[c2rust::src_loc = "1834:1"]
unsafe extern "C" fn nameNsPush(
    mut ctxt: xmlParserCtxtPtr,
    mut value: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut nsNr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    if (*ctxt).nameNr >= (*ctxt).nameMax {
        let mut tmp: *mut *const xmlChar = 0 as *mut *const xmlChar;
        let mut tmp2: *mut *mut std::ffi::c_void = 0 as *mut *mut std::ffi::c_void;
        (*ctxt).nameMax *= 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nameTab as *mut *mut xmlChar as *mut std::ffi::c_void,
            ((*ctxt).nameMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if tmp.is_null() {
            (*ctxt).nameMax /= 2 as std::ffi::c_int;
            current_block = 15600119448000751431;
        } else {
            (*ctxt).nameTab = tmp;
            tmp2 = xmlRealloc.expect("non-null function pointer")(
                (*ctxt).pushTab as *mut std::ffi::c_void,
                (((*ctxt).nameMax * 3 as std::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut std::ffi::c_void>() as size_t),
            ) as *mut *mut std::ffi::c_void;
            if tmp2.is_null() {
                (*ctxt).nameMax /= 2 as std::ffi::c_int;
                current_block = 15600119448000751431;
            } else {
                (*ctxt).pushTab = tmp2;
                current_block = 5720623009719927633;
            }
        }
        match current_block {
            5720623009719927633 => {}
            _ => {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return -(1 as std::ffi::c_int);
            }
        }
    }
    let ref mut fresh20 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh20 = value;
    (*ctxt).name = value;
    let ref mut fresh21 =
        *((*ctxt).pushTab).offset(((*ctxt).nameNr * 3 as std::ffi::c_int) as isize);
    *fresh21 = prefix as *mut std::ffi::c_void;
    let ref mut fresh22 = *((*ctxt).pushTab)
        .offset(((*ctxt).nameNr * 3 as std::ffi::c_int + 1 as std::ffi::c_int) as isize);
    *fresh22 = URI as *mut std::ffi::c_void;
    let ref mut fresh23 = *((*ctxt).pushTab)
        .offset(((*ctxt).nameNr * 3 as std::ffi::c_int + 2 as std::ffi::c_int) as isize);
    *fresh23 = nsNr as ptrdiff_t as *mut std::ffi::c_void;
    let fresh24 = (*ctxt).nameNr;
    (*ctxt).nameNr = (*ctxt).nameNr + 1;
    return fresh24;
}
#[c2rust::src_loc = "1877:1"]
unsafe extern "C" fn nameNsPop(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).nameNr <= 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    (*ctxt).nameNr -= 1;
    (*ctxt).nameNr;
    if (*ctxt).nameNr > 0 as std::ffi::c_int {
        (*ctxt).name = *((*ctxt).nameTab).offset(((*ctxt).nameNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).name = 0 as *const xmlChar;
    }
    ret = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    let ref mut fresh25 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh25 = 0 as *const xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1904:1"]
pub unsafe extern "C" fn namePush(
    mut ctxt: xmlParserCtxtPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).nameNr >= (*ctxt).nameMax {
        let mut tmp: *mut *const xmlChar = 0 as *mut *const xmlChar;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nameTab as *mut *mut xmlChar as *mut std::ffi::c_void,
            (((*ctxt).nameMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if tmp.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        } else {
            (*ctxt).nameTab = tmp;
            (*ctxt).nameMax *= 2 as std::ffi::c_int;
        }
    }
    let ref mut fresh26 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh26 = value;
    (*ctxt).name = value;
    let fresh27 = (*ctxt).nameNr;
    (*ctxt).nameNr = (*ctxt).nameNr + 1;
    return fresh27;
}
#[no_mangle]
#[c2rust::src_loc = "1935:1"]
pub unsafe extern "C" fn namePop(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() || (*ctxt).nameNr <= 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    (*ctxt).nameNr -= 1;
    (*ctxt).nameNr;
    if (*ctxt).nameNr > 0 as std::ffi::c_int {
        (*ctxt).name = *((*ctxt).nameTab).offset(((*ctxt).nameNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).name = 0 as *const xmlChar;
    }
    ret = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    let ref mut fresh28 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh28 = 0 as *const xmlChar;
    return ret;
}
#[c2rust::src_loc = "1952:1"]
unsafe extern "C" fn spacePush(
    mut ctxt: xmlParserCtxtPtr,
    mut val: std::ffi::c_int,
) -> std::ffi::c_int {
    if (*ctxt).spaceNr >= (*ctxt).spaceMax {
        let mut tmp: *mut std::ffi::c_int = 0 as *mut std::ffi::c_int;
        (*ctxt).spaceMax *= 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).spaceTab as *mut std::ffi::c_void,
            ((*ctxt).spaceMax as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
        ) as *mut std::ffi::c_int;
        if tmp.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            (*ctxt).spaceMax /= 2 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).spaceTab = tmp;
    }
    *((*ctxt).spaceTab).offset((*ctxt).spaceNr as isize) = val;
    (*ctxt).space =
        &mut *((*ctxt).spaceTab).offset((*ctxt).spaceNr as isize) as *mut std::ffi::c_int;
    let fresh29 = (*ctxt).spaceNr;
    (*ctxt).spaceNr = (*ctxt).spaceNr + 1;
    return fresh29;
}
#[c2rust::src_loc = "1971:1"]
unsafe extern "C" fn spacePop(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if (*ctxt).spaceNr <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    (*ctxt).spaceNr -= 1;
    (*ctxt).spaceNr;
    if (*ctxt).spaceNr > 0 as std::ffi::c_int {
        (*ctxt).space = &mut *((*ctxt).spaceTab)
            .offset(((*ctxt).spaceNr - 1 as std::ffi::c_int) as isize)
            as *mut std::ffi::c_int;
    } else {
        (*ctxt).space =
            &mut *((*ctxt).spaceTab).offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_int;
    }
    ret = *((*ctxt).spaceTab).offset((*ctxt).spaceNr as isize);
    *((*ctxt).spaceTab).offset((*ctxt).spaceNr as isize) = -(1 as std::ffi::c_int);
    return ret;
}
#[c2rust::src_loc = "2067:1"]
unsafe extern "C" fn xmlSHRINK(mut ctxt: xmlParserCtxtPtr) {
    xmlParserInputShrink((*ctxt).input);
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
}
#[c2rust::src_loc = "2077:1"]
unsafe extern "C" fn xmlGROW(mut ctxt: xmlParserCtxtPtr) {
    let mut curEnd: ptrdiff_t =
        ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as ptrdiff_t;
    let mut curBase: ptrdiff_t =
        ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as ptrdiff_t;
    if (curEnd > 10000000 as ptrdiff_t || curBase > 10000000 as ptrdiff_t)
        && (!((*(*ctxt).input).buf).is_null()
            && (*(*(*ctxt).input).buf).readcallback
                != Some(
                    xmlInputReadCallbackNop
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *mut std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ))
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"Huge input lookup\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlHaltParser(ctxt);
        return;
    }
    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    if (*(*ctxt).input).cur > (*(*ctxt).input).end || (*(*ctxt).input).cur < (*(*ctxt).input).base {
        xmlHaltParser(ctxt);
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"cur index out of bound\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if !((*(*ctxt).input).cur).is_null()
        && *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
}
#[no_mangle]
#[c2rust::src_loc = "2137:1"]
pub unsafe extern "C" fn xmlSkipBlankChars(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).inputNr == 1 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_DTD as std::ffi::c_int
    {
        let mut cur: *const xmlChar = 0 as *const xmlChar;
        cur = (*(*ctxt).input).cur;
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            cur = cur.offset(1);
            cur;
            res += 1;
            res;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                (*(*ctxt).input).cur = cur;
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                cur = (*(*ctxt).input).cur;
            }
        }
        (*(*ctxt).input).cur = cur;
    } else {
        let mut expandPE: std::ffi::c_int = ((*ctxt).external != 0 as std::ffi::c_int
            || (*ctxt).inputNr != 1 as std::ffi::c_int)
            as std::ffi::c_int;
        loop {
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                    && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                xmlNextChar(ctxt);
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == '%' as i32 {
                if expandPE == 0 as std::ffi::c_int
                    || (*((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int
                            <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                <= 0xa as std::ffi::c_int
                        || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 0xd as std::ffi::c_int)
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 0 as std::ffi::c_int
                {
                    break;
                }
                xmlParsePEReference(ctxt);
            } else {
                if !(*(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int) {
                    break;
                }
                if (*ctxt).inputNr <= 1 as std::ffi::c_int {
                    break;
                }
                xmlPopInput(ctxt);
            }
            res += 1;
            res;
        }
    }
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "2215:1"]
pub unsafe extern "C" fn xmlPopInput(mut ctxt: xmlParserCtxtPtr) -> xmlChar {
    if ctxt.is_null() || (*ctxt).inputNr <= 1 as std::ffi::c_int {
        return 0 as xmlChar;
    }
    if *__xmlParserDebugEntities() != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Popping input %d\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).inputNr,
        );
    }
    if (*ctxt).inputNr > 1 as std::ffi::c_int
        && (*ctxt).inSubset == 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"Unfinished entity outside the DTD\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlFreeInputStream(inputPop(ctxt));
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    return *(*(*ctxt).input).cur;
}
#[no_mangle]
#[c2rust::src_loc = "2240:1"]
pub unsafe extern "C" fn xmlPushInput(
    mut ctxt: xmlParserCtxtPtr,
    mut input: xmlParserInputPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if input.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if *__xmlParserDebugEntities() != 0 {
        if !((*ctxt).input).is_null() && !((*(*ctxt).input).filename).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s(%d): \0" as *const u8 as *const std::ffi::c_char,
                (*(*ctxt).input).filename,
                (*(*ctxt).input).line,
            );
        }
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Pushing input %d : %.30s\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).inputNr + 1 as std::ffi::c_int,
            (*input).cur,
        );
    }
    if (*ctxt).inputNr > 40 as std::ffi::c_int
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        || (*ctxt).inputNr > 1024 as std::ffi::c_int
    {
        xmlFatalErr(ctxt, XML_ERR_ENTITY_LOOP, 0 as *const std::ffi::c_char);
        while (*ctxt).inputNr > 1 as std::ffi::c_int {
            xmlFreeInputStream(inputPop(ctxt));
        }
        return -(1 as std::ffi::c_int);
    }
    ret = inputPush(ctxt, input);
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2282:1"]
pub unsafe extern "C" fn xmlParseCharRef(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut val: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '#' as i32
        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
            == 'x' as i32
    {
        (*ctxt).nbChars += 3 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 3 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        while *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
            let fresh30 = count;
            count = count + 1;
            if fresh30 > 20 as std::ffi::c_int {
                count = 0 as std::ffi::c_int;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int >= '0' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= '9' as i32
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - '0' as i32);
            } else if *(*(*ctxt).input).cur as std::ffi::c_int >= 'a' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 'f' as i32
                && count < 20 as std::ffi::c_int
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - 'a' as i32)
                    + 10 as std::ffi::c_int;
            } else if *(*(*ctxt).input).cur as std::ffi::c_int >= 'A' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 'F' as i32
                && count < 20 as std::ffi::c_int
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - 'A' as i32)
                    + 10 as std::ffi::c_int;
            } else {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_INVALID_HEX_CHARREF,
                    0 as *const std::ffi::c_char,
                );
                val = 0 as std::ffi::c_int;
                break;
            }
            if val > 0x110000 as std::ffi::c_int {
                val = 0x110000 as std::ffi::c_int;
            }
            xmlNextChar(ctxt);
            count += 1;
            count;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ';' as i32 {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
            (*ctxt).nbChars += 1;
            (*ctxt).nbChars;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
            (*(*ctxt).input).cur;
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '#' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        while *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
            let fresh31 = count;
            count = count + 1;
            if fresh31 > 20 as std::ffi::c_int {
                count = 0 as std::ffi::c_int;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int >= '0' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= '9' as i32
            {
                val = val * 10 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - '0' as i32);
                if val > 0x110000 as std::ffi::c_int {
                    val = 0x110000 as std::ffi::c_int;
                }
                xmlNextChar(ctxt);
                count += 1;
                count;
            } else {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_INVALID_DEC_CHARREF,
                    0 as *const std::ffi::c_char,
                );
                val = 0 as std::ffi::c_int;
                break;
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ';' as i32 {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
            (*ctxt).nbChars += 1;
            (*ctxt).nbChars;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
            (*(*ctxt).input).cur;
        }
    } else {
        xmlFatalErr(ctxt, XML_ERR_INVALID_CHARREF, 0 as *const std::ffi::c_char);
    }
    if val >= 0x110000 as std::ffi::c_int {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"xmlParseCharRef: character reference out of bounds\n\0" as *const u8
                as *const std::ffi::c_char,
            val,
        );
    } else if if val < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= val && val <= 0xa as std::ffi::c_int
            || val == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= val && val <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= val && val <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= val && val <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } != 0
    {
        return val;
    } else {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"xmlParseCharRef: invalid xmlChar value %d\n\0" as *const u8
                as *const std::ffi::c_char,
            val,
        );
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2394:1"]
unsafe extern "C" fn xmlParseStringCharRef(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut ptr: *const xmlChar = 0 as *const xmlChar;
    let mut cur: xmlChar = 0;
    let mut val: std::ffi::c_int = 0 as std::ffi::c_int;
    if str.is_null() || (*str).is_null() {
        return 0 as std::ffi::c_int;
    }
    ptr = *str;
    cur = *ptr;
    if cur as std::ffi::c_int == '&' as i32
        && *ptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
        && *ptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
    {
        ptr = ptr.offset(3 as std::ffi::c_int as isize);
        cur = *ptr;
        while cur as std::ffi::c_int != ';' as i32 {
            if cur as std::ffi::c_int >= '0' as i32 && cur as std::ffi::c_int <= '9' as i32 {
                val = val * 16 as std::ffi::c_int + (cur as std::ffi::c_int - '0' as i32);
            } else if cur as std::ffi::c_int >= 'a' as i32 && cur as std::ffi::c_int <= 'f' as i32 {
                val = val * 16 as std::ffi::c_int
                    + (cur as std::ffi::c_int - 'a' as i32)
                    + 10 as std::ffi::c_int;
            } else if cur as std::ffi::c_int >= 'A' as i32 && cur as std::ffi::c_int <= 'F' as i32 {
                val = val * 16 as std::ffi::c_int
                    + (cur as std::ffi::c_int - 'A' as i32)
                    + 10 as std::ffi::c_int;
            } else {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_INVALID_HEX_CHARREF,
                    0 as *const std::ffi::c_char,
                );
                val = 0 as std::ffi::c_int;
                break;
            }
            if val > 0x110000 as std::ffi::c_int {
                val = 0x110000 as std::ffi::c_int;
            }
            ptr = ptr.offset(1);
            ptr;
            cur = *ptr;
        }
        if cur as std::ffi::c_int == ';' as i32 {
            ptr = ptr.offset(1);
            ptr;
        }
    } else if cur as std::ffi::c_int == '&' as i32
        && *ptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
    {
        ptr = ptr.offset(2 as std::ffi::c_int as isize);
        cur = *ptr;
        while cur as std::ffi::c_int != ';' as i32 {
            if cur as std::ffi::c_int >= '0' as i32 && cur as std::ffi::c_int <= '9' as i32 {
                val = val * 10 as std::ffi::c_int + (cur as std::ffi::c_int - '0' as i32);
                if val > 0x110000 as std::ffi::c_int {
                    val = 0x110000 as std::ffi::c_int;
                }
                ptr = ptr.offset(1);
                ptr;
                cur = *ptr;
            } else {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_INVALID_DEC_CHARREF,
                    0 as *const std::ffi::c_char,
                );
                val = 0 as std::ffi::c_int;
                break;
            }
        }
        if cur as std::ffi::c_int == ';' as i32 {
            ptr = ptr.offset(1);
            ptr;
        }
    } else {
        xmlFatalErr(ctxt, XML_ERR_INVALID_CHARREF, 0 as *const std::ffi::c_char);
        return 0 as std::ffi::c_int;
    }
    *str = ptr;
    if val >= 0x110000 as std::ffi::c_int {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"xmlParseStringCharRef: character reference out of bounds\n\0" as *const u8
                as *const std::ffi::c_char,
            val,
        );
    } else if if val < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= val && val <= 0xa as std::ffi::c_int
            || val == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= val && val <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= val && val <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= val && val <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } != 0
    {
        return val;
    } else {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"xmlParseStringCharRef: invalid xmlChar value %d\n\0" as *const u8
                as *const std::ffi::c_char,
            val,
        );
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2502:1"]
pub unsafe extern "C" fn xmlParserHandlePEReference(mut ctxt: xmlParserCtxtPtr) {
    match (*ctxt).instate as std::ffi::c_int {
        8 => return,
        5 => return,
        6 => return,
        9 => return,
        -1 => {
            xmlFatalErr(ctxt, XML_ERR_PEREF_AT_EOF, 0 as *const std::ffi::c_char);
            return;
        }
        4 | 0 | 1 => {
            xmlFatalErr(ctxt, XML_ERR_PEREF_IN_PROLOG, 0 as *const std::ffi::c_char);
            return;
        }
        10 | 7 | 12 | 2 | 13 | 16 => return,
        14 => {
            xmlFatalErr(ctxt, XML_ERR_PEREF_IN_EPILOG, 0 as *const std::ffi::c_char);
            return;
        }
        11 => return,
        3 => {
            if (*ctxt).external == 0 as std::ffi::c_int && (*ctxt).inputNr == 1 as std::ffi::c_int {
                return;
            }
            if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int
                    <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        <= 0xa as std::ffi::c_int
                || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0xd as std::ffi::c_int
                || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                return;
            }
        }
        15 => return,
        _ => {}
    }
    xmlParsePEReference(ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "2595:1"]
pub unsafe extern "C" fn xmlStringLenDecodeEntities(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
    mut what: std::ffi::c_int,
    mut end: xmlChar,
    mut end2: xmlChar,
    mut end3: xmlChar,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
    let mut buffer_size: size_t = 0 as size_t;
    let mut nbchars: size_t = 0 as size_t;
    let mut current: *mut xmlChar = 0 as *mut xmlChar;
    let mut rep: *mut xmlChar = 0 as *mut xmlChar;
    let mut last: *const xmlChar = 0 as *const xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if ctxt.is_null() || str.is_null() || len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    last = str.offset(len as isize);
    if (*ctxt).depth > 40 as std::ffi::c_int
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        || (*ctxt).depth > 1024 as std::ffi::c_int
    {
        xmlFatalErr(ctxt, XML_ERR_ENTITY_LOOP, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    buffer_size = 300 as size_t;
    buffer = xmlMallocAtomic.expect("non-null function pointer")(buffer_size) as *mut xmlChar;
    if buffer.is_null() {
        current_block = 2075171600515987330;
    } else {
        if str < last {
            c = xmlStringCurrentChar(ctxt, str, &mut l);
        } else {
            c = 0 as std::ffi::c_int;
        }
        's_63: loop {
            if !(c != 0 as std::ffi::c_int
                && c != end as std::ffi::c_int
                && c != end2 as std::ffi::c_int
                && c != end3 as std::ffi::c_int)
            {
                current_block = 13740693533991687037;
                break;
            }
            if c == 0 as std::ffi::c_int {
                current_block = 13740693533991687037;
                break;
            }
            if c == '&' as i32
                && *str.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
            {
                let mut val: std::ffi::c_int = xmlParseStringCharRef(ctxt, &mut str);
                if val == 0 as std::ffi::c_int {
                    current_block = 6035558284325663985;
                    break;
                }
                if 0 as std::ffi::c_int == 1 as std::ffi::c_int {
                    let fresh32 = nbchars;
                    nbchars = nbchars.wrapping_add(1);
                    *buffer.offset(fresh32 as isize) = val as xmlChar;
                } else {
                    nbchars = nbchars.wrapping_add(xmlCopyCharMultiByte(
                        &mut *buffer.offset(nbchars as isize),
                        val,
                    ) as size_t);
                }
                if nbchars.wrapping_add(100 as size_t) > buffer_size {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    let mut new_size: size_t = buffer_size
                        .wrapping_mul(2 as size_t)
                        .wrapping_add(100 as size_t);
                    if new_size < buffer_size {
                        current_block = 2075171600515987330;
                        break;
                    }
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        new_size,
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        current_block = 2075171600515987330;
                        break;
                    }
                    buffer = tmp;
                    buffer_size = new_size;
                }
            } else if c == '&' as i32 && what & XML_SUBSTITUTE_REF != 0 {
                if *__xmlParserDebugEntities() != 0 {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"String decoding Entity Reference: %.30s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        str,
                    );
                }
                ent = xmlParseStringEntityRef(ctxt, &mut str);
                xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t);
                if !ent.is_null() {
                    (*ctxt).nbentities = ((*ctxt).nbentities)
                        .wrapping_add(((*ent).checked / 2 as std::ffi::c_int) as std::ffi::c_ulong);
                }
                if !ent.is_null()
                    && (*ent).etype as std::ffi::c_uint
                        == XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int as std::ffi::c_uint
                {
                    if !((*ent).content).is_null() {
                        if 0 as std::ffi::c_int == 1 as std::ffi::c_int {
                            let fresh33 = nbchars;
                            nbchars = nbchars.wrapping_add(1);
                            *buffer.offset(fresh33 as isize) =
                                *((*ent).content).offset(0 as std::ffi::c_int as isize);
                        } else {
                            nbchars = nbchars.wrapping_add(xmlCopyCharMultiByte(
                                &mut *buffer.offset(nbchars as isize),
                                *((*ent).content).offset(0 as std::ffi::c_int as isize)
                                    as std::ffi::c_int,
                            ) as size_t);
                        }
                        if nbchars.wrapping_add(100 as size_t) > buffer_size {
                            let mut tmp_0: *mut xmlChar = 0 as *mut xmlChar;
                            let mut new_size_0: size_t = buffer_size
                                .wrapping_mul(2 as size_t)
                                .wrapping_add(100 as size_t);
                            if new_size_0 < buffer_size {
                                current_block = 2075171600515987330;
                                break;
                            }
                            tmp_0 = xmlRealloc.expect("non-null function pointer")(
                                buffer as *mut std::ffi::c_void,
                                new_size_0,
                            ) as *mut xmlChar;
                            if tmp_0.is_null() {
                                current_block = 2075171600515987330;
                                break;
                            }
                            buffer = tmp_0;
                            buffer_size = new_size_0;
                        }
                    } else {
                        xmlFatalErrMsg(
                            ctxt,
                            XML_ERR_INTERNAL_ERROR,
                            b"predefined entity has no content\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        current_block = 6035558284325663985;
                        break;
                    }
                } else if !ent.is_null() && !((*ent).content).is_null() {
                    (*ctxt).depth += 1;
                    (*ctxt).depth;
                    rep = xmlStringDecodeEntities(
                        ctxt,
                        (*ent).content,
                        what,
                        0 as xmlChar,
                        0 as xmlChar,
                        0 as xmlChar,
                    );
                    (*ctxt).depth -= 1;
                    (*ctxt).depth;
                    if rep.is_null() {
                        current_block = 6035558284325663985;
                        break;
                    }
                    current = rep;
                    while *current as std::ffi::c_int != 0 as std::ffi::c_int {
                        let fresh34 = current;
                        current = current.offset(1);
                        let fresh35 = nbchars;
                        nbchars = nbchars.wrapping_add(1);
                        *buffer.offset(fresh35 as isize) = *fresh34;
                        if !(nbchars.wrapping_add(100 as size_t) > buffer_size) {
                            continue;
                        }
                        if xmlParserEntityCheck(ctxt, nbchars, ent, 0 as size_t) != 0 {
                            current_block = 6035558284325663985;
                            break 's_63;
                        }
                        let mut tmp_1: *mut xmlChar = 0 as *mut xmlChar;
                        let mut new_size_1: size_t = buffer_size
                            .wrapping_mul(2 as size_t)
                            .wrapping_add(100 as size_t);
                        if new_size_1 < buffer_size {
                            current_block = 2075171600515987330;
                            break 's_63;
                        }
                        tmp_1 = xmlRealloc.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                            new_size_1,
                        ) as *mut xmlChar;
                        if tmp_1.is_null() {
                            current_block = 2075171600515987330;
                            break 's_63;
                        }
                        buffer = tmp_1;
                        buffer_size = new_size_1;
                    }
                    xmlFree.expect("non-null function pointer")(rep as *mut std::ffi::c_void);
                    rep = 0 as *mut xmlChar;
                } else if !ent.is_null() {
                    let mut i: std::ffi::c_int = xmlStrlen((*ent).name);
                    let mut cur: *const xmlChar = (*ent).name;
                    let fresh36 = nbchars;
                    nbchars = nbchars.wrapping_add(1);
                    *buffer.offset(fresh36 as isize) = '&' as i32 as xmlChar;
                    if nbchars
                        .wrapping_add(i as size_t)
                        .wrapping_add(100 as size_t)
                        > buffer_size
                    {
                        let mut tmp_2: *mut xmlChar = 0 as *mut xmlChar;
                        let mut new_size_2: size_t = buffer_size
                            .wrapping_mul(2 as size_t)
                            .wrapping_add(i as size_t)
                            .wrapping_add(100 as size_t);
                        if new_size_2 < buffer_size {
                            current_block = 2075171600515987330;
                            break;
                        }
                        tmp_2 = xmlRealloc.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                            new_size_2,
                        ) as *mut xmlChar;
                        if tmp_2.is_null() {
                            current_block = 2075171600515987330;
                            break;
                        }
                        buffer = tmp_2;
                        buffer_size = new_size_2;
                    }
                    while i > 0 as std::ffi::c_int {
                        let fresh37 = cur;
                        cur = cur.offset(1);
                        let fresh38 = nbchars;
                        nbchars = nbchars.wrapping_add(1);
                        *buffer.offset(fresh38 as isize) = *fresh37;
                        i -= 1;
                        i;
                    }
                    let fresh39 = nbchars;
                    nbchars = nbchars.wrapping_add(1);
                    *buffer.offset(fresh39 as isize) = ';' as i32 as xmlChar;
                }
            } else if c == '%' as i32 && what & XML_SUBSTITUTE_PEREF != 0 {
                if *__xmlParserDebugEntities() != 0 {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"String decoding PE Reference: %.30s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        str,
                    );
                }
                ent = xmlParseStringPEReference(ctxt, &mut str);
                xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t);
                if !ent.is_null() {
                    (*ctxt).nbentities = ((*ctxt).nbentities)
                        .wrapping_add(((*ent).checked / 2 as std::ffi::c_int) as std::ffi::c_ulong);
                }
                if !ent.is_null() {
                    if ((*ent).content).is_null() {
                        if (*ctxt).options & XML_PARSE_NOENT as std::ffi::c_int
                            != 0 as std::ffi::c_int
                            || (*ctxt).options & XML_PARSE_DTDVALID as std::ffi::c_int
                                != 0 as std::ffi::c_int
                            || (*ctxt).validate != 0 as std::ffi::c_int
                        {
                            xmlLoadEntityContent(ctxt, ent);
                        } else {
                            xmlWarningMsg(
                                ctxt,
                                XML_ERR_ENTITY_PROCESSING,
                                b"not validating will not read content for PE entity %s\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                (*ent).name,
                                0 as *const xmlChar,
                            );
                        }
                    }
                    (*ctxt).depth += 1;
                    (*ctxt).depth;
                    rep = xmlStringDecodeEntities(
                        ctxt,
                        (*ent).content,
                        what,
                        0 as xmlChar,
                        0 as xmlChar,
                        0 as xmlChar,
                    );
                    (*ctxt).depth -= 1;
                    (*ctxt).depth;
                    if rep.is_null() {
                        current_block = 6035558284325663985;
                        break;
                    }
                    current = rep;
                    while *current as std::ffi::c_int != 0 as std::ffi::c_int {
                        let fresh40 = current;
                        current = current.offset(1);
                        let fresh41 = nbchars;
                        nbchars = nbchars.wrapping_add(1);
                        *buffer.offset(fresh41 as isize) = *fresh40;
                        if !(nbchars.wrapping_add(100 as size_t) > buffer_size) {
                            continue;
                        }
                        if xmlParserEntityCheck(ctxt, nbchars, ent, 0 as size_t) != 0 {
                            current_block = 6035558284325663985;
                            break 's_63;
                        }
                        let mut tmp_3: *mut xmlChar = 0 as *mut xmlChar;
                        let mut new_size_3: size_t = buffer_size
                            .wrapping_mul(2 as size_t)
                            .wrapping_add(100 as size_t);
                        if new_size_3 < buffer_size {
                            current_block = 2075171600515987330;
                            break 's_63;
                        }
                        tmp_3 = xmlRealloc.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                            new_size_3,
                        ) as *mut xmlChar;
                        if tmp_3.is_null() {
                            current_block = 2075171600515987330;
                            break 's_63;
                        }
                        buffer = tmp_3;
                        buffer_size = new_size_3;
                    }
                    xmlFree.expect("non-null function pointer")(rep as *mut std::ffi::c_void);
                    rep = 0 as *mut xmlChar;
                }
            } else {
                if l == 1 as std::ffi::c_int {
                    let fresh42 = nbchars;
                    nbchars = nbchars.wrapping_add(1);
                    *buffer.offset(fresh42 as isize) = c as xmlChar;
                } else {
                    nbchars = nbchars.wrapping_add(xmlCopyCharMultiByte(
                        &mut *buffer.offset(nbchars as isize),
                        c,
                    ) as size_t);
                }
                str = str.offset(l as isize);
                if nbchars.wrapping_add(100 as size_t) > buffer_size {
                    let mut tmp_4: *mut xmlChar = 0 as *mut xmlChar;
                    let mut new_size_4: size_t = buffer_size
                        .wrapping_mul(2 as size_t)
                        .wrapping_add(100 as size_t);
                    if new_size_4 < buffer_size {
                        current_block = 2075171600515987330;
                        break;
                    }
                    tmp_4 = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        new_size_4,
                    ) as *mut xmlChar;
                    if tmp_4.is_null() {
                        current_block = 2075171600515987330;
                        break;
                    }
                    buffer = tmp_4;
                    buffer_size = new_size_4;
                }
            }
            if str < last {
                c = xmlStringCurrentChar(ctxt, str, &mut l);
            } else {
                c = 0 as std::ffi::c_int;
            }
        }
        match current_block {
            2075171600515987330 => {}
            6035558284325663985 => {}
            _ => {
                *buffer.offset(nbchars as isize) = 0 as xmlChar;
                return buffer;
            }
        }
    }
    match current_block {
        2075171600515987330 => {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        }
        _ => {}
    }
    if !rep.is_null() {
        xmlFree.expect("non-null function pointer")(rep as *mut std::ffi::c_void);
    }
    if !buffer.is_null() {
        xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "2785:1"]
pub unsafe extern "C" fn xmlStringDecodeEntities(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut what: std::ffi::c_int,
    mut end: xmlChar,
    mut end2: xmlChar,
    mut end3: xmlChar,
) -> *mut xmlChar {
    if ctxt.is_null() || str.is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlStringLenDecodeEntities(ctxt, str, xmlStrlen(str), what, end, end2, end3);
}
#[c2rust::src_loc = "2811:1"]
unsafe extern "C" fn areBlanks(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
    mut blank_chars: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut lastChild: xmlNodePtr = 0 as *mut xmlNode;
    if (*(*ctxt).sax).ignorableWhitespace == (*(*ctxt).sax).characters {
        return 0 as std::ffi::c_int;
    }
    if ((*ctxt).space).is_null()
        || *(*ctxt).space == 1 as std::ffi::c_int
        || *(*ctxt).space == -(2 as std::ffi::c_int)
    {
        return 0 as std::ffi::c_int;
    }
    if blank_chars == 0 as std::ffi::c_int {
        i = 0 as std::ffi::c_int;
        while i < len {
            if !(*str.offset(i as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *str.offset(i as isize) as std::ffi::c_int
                    && *str.offset(i as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *str.offset(i as isize) as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                return 0 as std::ffi::c_int;
            }
            i += 1;
            i;
        }
    }
    if ((*ctxt).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*ctxt).myDoc).is_null() {
        ret = xmlIsMixedElement((*ctxt).myDoc, (*(*ctxt).node).name);
        if ret == 0 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if ret == 1 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
        && *(*(*ctxt).input).cur as std::ffi::c_int != 0xd as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    if ((*(*ctxt).node).children).is_null()
        && *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        return 0 as std::ffi::c_int;
    }
    lastChild = xmlGetLastChild((*ctxt).node as *const xmlNode);
    if lastChild.is_null() {
        if (*(*ctxt).node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*(*ctxt).node).content).is_null()
        {
            return 0 as std::ffi::c_int;
        }
    } else if xmlNodeIsText(lastChild as *const xmlNode) != 0 {
        return 0 as std::ffi::c_int;
    } else if !((*(*ctxt).node).children).is_null() && xmlNodeIsText((*(*ctxt).node).children) != 0
    {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2892:1"]
pub unsafe extern "C" fn xmlSplitQName(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const xmlChar,
    mut prefix: *mut *mut xmlChar,
) -> *mut xmlChar {
    let mut buf: [xmlChar; 105] = [0; 105];
    let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut max: std::ffi::c_int = XML_MAX_NAMELEN;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *const xmlChar = name;
    let mut c: std::ffi::c_int = 0;
    if prefix.is_null() {
        return 0 as *mut xmlChar;
    }
    *prefix = 0 as *mut xmlChar;
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32 {
        return xmlStrdup(name);
    }
    let fresh43 = cur;
    cur = cur.offset(1);
    c = *fresh43 as std::ffi::c_int;
    while c != 0 as std::ffi::c_int && c != ':' as i32 && len < max {
        let fresh44 = len;
        len = len + 1;
        buf[fresh44 as usize] = c as xmlChar;
        let fresh45 = cur;
        cur = cur.offset(1);
        c = *fresh45 as std::ffi::c_int;
    }
    if len >= max {
        max = len * 2 as std::ffi::c_int;
        buffer = xmlMallocAtomic.expect("non-null function pointer")(
            (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
        ) as *mut xmlChar;
        if buffer.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return 0 as *mut xmlChar;
        }
        memcpy(
            buffer as *mut std::ffi::c_void,
            buf.as_mut_ptr() as *const std::ffi::c_void,
            len as size_t,
        );
        while c != 0 as std::ffi::c_int && c != ':' as i32 {
            if len + 10 as std::ffi::c_int > max {
                let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                max *= 2 as std::ffi::c_int;
                tmp = xmlRealloc.expect("non-null function pointer")(
                    buffer as *mut std::ffi::c_void,
                    (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                ) as *mut xmlChar;
                if tmp.is_null() {
                    xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                    xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                    return 0 as *mut xmlChar;
                }
                buffer = tmp;
            }
            let fresh46 = len;
            len = len + 1;
            *buffer.offset(fresh46 as isize) = c as xmlChar;
            let fresh47 = cur;
            cur = cur.offset(1);
            c = *fresh47 as std::ffi::c_int;
        }
        *buffer.offset(len as isize) = 0 as xmlChar;
    }
    if c == ':' as i32 && *cur as std::ffi::c_int == 0 as std::ffi::c_int {
        if !buffer.is_null() {
            xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
        }
        *prefix = 0 as *mut xmlChar;
        return xmlStrdup(name);
    }
    if buffer.is_null() {
        ret = xmlStrndup(buf.as_mut_ptr(), len);
    } else {
        ret = buffer;
        buffer = 0 as *mut xmlChar;
        max = XML_MAX_NAMELEN;
    }
    if c == ':' as i32 {
        c = *cur as std::ffi::c_int;
        *prefix = ret;
        if c == 0 as std::ffi::c_int {
            return xmlStrndup(
                b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                0 as std::ffi::c_int,
            );
        }
        len = 0 as std::ffi::c_int;
        if !(c >= 0x61 as std::ffi::c_int && c <= 0x7a as std::ffi::c_int
            || c >= 0x41 as std::ffi::c_int && c <= 0x5a as std::ffi::c_int
            || c == '_' as i32
            || c == ':' as i32)
        {
            let mut l: std::ffi::c_int = 0;
            let mut first: std::ffi::c_int = xmlStringCurrentChar(ctxt, cur, &mut l);
            if !((if first < 0x100 as std::ffi::c_int {
                (0x41 as std::ffi::c_int <= first && first <= 0x5a as std::ffi::c_int
                    || 0x61 as std::ffi::c_int <= first && first <= 0x7a as std::ffi::c_int
                    || 0xc0 as std::ffi::c_int <= first && first <= 0xd6 as std::ffi::c_int
                    || 0xd8 as std::ffi::c_int <= first && first <= 0xf6 as std::ffi::c_int
                    || 0xf8 as std::ffi::c_int <= first) as std::ffi::c_int
            } else {
                xmlCharInRange(first as std::ffi::c_uint, &xmlIsBaseCharGroup)
            }) != 0
                || (if first < 0x100 as std::ffi::c_int {
                    0 as std::ffi::c_int
                } else {
                    (0x4e00 as std::ffi::c_int <= first && first <= 0x9fa5 as std::ffi::c_int
                        || first == 0x3007 as std::ffi::c_int
                        || 0x3021 as std::ffi::c_int <= first && first <= 0x3029 as std::ffi::c_int)
                        as std::ffi::c_int
                }) != 0)
                && first != '_' as i32
            {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_NS_ERR_QNAME,
                    b"Name %s is not XML Namespace compliant\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                );
            }
        }
        cur = cur.offset(1);
        cur;
        while c != 0 as std::ffi::c_int && len < max {
            let fresh48 = len;
            len = len + 1;
            buf[fresh48 as usize] = c as xmlChar;
            let fresh49 = cur;
            cur = cur.offset(1);
            c = *fresh49 as std::ffi::c_int;
        }
        if len >= max {
            max = len * 2 as std::ffi::c_int;
            buffer = xmlMallocAtomic.expect("non-null function pointer")(
                (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buffer.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return 0 as *mut xmlChar;
            }
            memcpy(
                buffer as *mut std::ffi::c_void,
                buf.as_mut_ptr() as *const std::ffi::c_void,
                len as size_t,
            );
            while c != 0 as std::ffi::c_int {
                if len + 10 as std::ffi::c_int > max {
                    let mut tmp_0: *mut xmlChar = 0 as *mut xmlChar;
                    max *= 2 as std::ffi::c_int;
                    tmp_0 = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp_0.is_null() {
                        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    buffer = tmp_0;
                }
                let fresh50 = len;
                len = len + 1;
                *buffer.offset(fresh50 as isize) = c as xmlChar;
                let fresh51 = cur;
                cur = cur.offset(1);
                c = *fresh51 as std::ffi::c_int;
            }
            *buffer.offset(len as isize) = 0 as xmlChar;
        }
        if buffer.is_null() {
            ret = xmlStrndup(buf.as_mut_ptr(), len);
        } else {
            ret = buffer;
        }
    }
    return ret;
}
#[c2rust::src_loc = "3076:1"]
unsafe extern "C" fn xmlIsNameStartChar(
    mut ctxt: xmlParserCtxtPtr,
    mut c: std::ffi::c_int,
) -> std::ffi::c_int {
    if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int == 0 as std::ffi::c_int {
        if c != ' ' as i32
            && c != '>' as i32
            && c != '/' as i32
            && (c >= 'a' as i32 && c <= 'z' as i32
                || c >= 'A' as i32 && c <= 'Z' as i32
                || c == '_' as i32
                || c == ':' as i32
                || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
                || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
                || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
                || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
                || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
                || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
                || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
                || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
                || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
                || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
                || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
                || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int)
        {
            return 1 as std::ffi::c_int;
        }
    } else if (if c < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
    } else {
        xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                || c == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
        || c == '_' as i32
        || c == ':' as i32
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3107:1"]
unsafe extern "C" fn xmlIsNameChar(
    mut ctxt: xmlParserCtxtPtr,
    mut c: std::ffi::c_int,
) -> std::ffi::c_int {
    if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int == 0 as std::ffi::c_int {
        if c != ' ' as i32
            && c != '>' as i32
            && c != '/' as i32
            && (c >= 'a' as i32 && c <= 'z' as i32
                || c >= 'A' as i32 && c <= 'Z' as i32
                || c >= '0' as i32 && c <= '9' as i32
                || c == '_' as i32
                || c == ':' as i32
                || c == '-' as i32
                || c == '.' as i32
                || c == 0xb7 as std::ffi::c_int
                || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
                || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
                || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
                || c >= 0x300 as std::ffi::c_int && c <= 0x36f as std::ffi::c_int
                || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
                || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
                || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
                || c >= 0x203f as std::ffi::c_int && c <= 0x2040 as std::ffi::c_int
                || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
                || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
                || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
                || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
                || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
                || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int)
        {
            return 1 as std::ffi::c_int;
        }
    } else if (if c < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
    } else {
        xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                || c == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (0x30 as std::ffi::c_int <= c && c <= 0x39 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsDigitGroup)
        }) != 0
        || c == '.' as i32
        || c == '-' as i32
        || c == '_' as i32
        || c == ':' as i32
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3149:1"]
unsafe extern "C" fn xmlParseNameComplex(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    c = xmlCurrentChar(ctxt, &mut l);
    if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int == 0 as std::ffi::c_int {
        if c == ' ' as i32
            || c == '>' as i32
            || c == '/' as i32
            || !(c >= 'a' as i32 && c <= 'z' as i32
                || c >= 'A' as i32 && c <= 'Z' as i32
                || c == '_' as i32
                || c == ':' as i32
                || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
                || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
                || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
                || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
                || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
                || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
                || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
                || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
                || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
                || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
                || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
                || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int)
        {
            return 0 as *const xmlChar;
        }
        len += l;
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        c = xmlCurrentChar(ctxt, &mut l);
        while c != ' ' as i32
            && c != '>' as i32
            && c != '/' as i32
            && (c >= 'a' as i32 && c <= 'z' as i32
                || c >= 'A' as i32 && c <= 'Z' as i32
                || c >= '0' as i32 && c <= '9' as i32
                || c == '_' as i32
                || c == ':' as i32
                || c == '-' as i32
                || c == '.' as i32
                || c == 0xb7 as std::ffi::c_int
                || c >= 0xc0 as std::ffi::c_int && c <= 0xd6 as std::ffi::c_int
                || c >= 0xd8 as std::ffi::c_int && c <= 0xf6 as std::ffi::c_int
                || c >= 0xf8 as std::ffi::c_int && c <= 0x2ff as std::ffi::c_int
                || c >= 0x300 as std::ffi::c_int && c <= 0x36f as std::ffi::c_int
                || c >= 0x370 as std::ffi::c_int && c <= 0x37d as std::ffi::c_int
                || c >= 0x37f as std::ffi::c_int && c <= 0x1fff as std::ffi::c_int
                || c >= 0x200c as std::ffi::c_int && c <= 0x200d as std::ffi::c_int
                || c >= 0x203f as std::ffi::c_int && c <= 0x2040 as std::ffi::c_int
                || c >= 0x2070 as std::ffi::c_int && c <= 0x218f as std::ffi::c_int
                || c >= 0x2c00 as std::ffi::c_int && c <= 0x2fef as std::ffi::c_int
                || c >= 0x3001 as std::ffi::c_int && c <= 0xd7ff as std::ffi::c_int
                || c >= 0xf900 as std::ffi::c_int && c <= 0xfdcf as std::ffi::c_int
                || c >= 0xfdf0 as std::ffi::c_int && c <= 0xfffd as std::ffi::c_int
                || c >= 0x10000 as std::ffi::c_int && c <= 0xeffff as std::ffi::c_int)
        {
            let fresh52 = count;
            count = count + 1;
            if fresh52 > XML_PARSER_CHUNK_SIZE {
                count = 0 as std::ffi::c_int;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *const xmlChar;
                }
            }
            len += l;
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
            c = xmlCurrentChar(ctxt, &mut l);
        }
    } else {
        if c == ' ' as i32
            || c == '>' as i32
            || c == '/' as i32
            || !((if c < 0x100 as std::ffi::c_int {
                (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
                    || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
                    || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
                    || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
                    || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
            } else {
                xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
            }) != 0
                || (if c < 0x100 as std::ffi::c_int {
                    0 as std::ffi::c_int
                } else {
                    (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                        || c == 0x3007 as std::ffi::c_int
                        || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                        as std::ffi::c_int
                }) != 0)
                && c != '_' as i32
                && c != ':' as i32
        {
            return 0 as *const xmlChar;
        }
        len += l;
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        c = xmlCurrentChar(ctxt, &mut l);
        while c != ' ' as i32
            && c != '>' as i32
            && c != '/' as i32
            && ((if c < 0x100 as std::ffi::c_int {
                (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
                    || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
                    || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
                    || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
                    || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
            } else {
                xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
            }) != 0
                || (if c < 0x100 as std::ffi::c_int {
                    0 as std::ffi::c_int
                } else {
                    (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                        || c == 0x3007 as std::ffi::c_int
                        || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                        as std::ffi::c_int
                }) != 0
                || (if c < 0x100 as std::ffi::c_int {
                    (0x30 as std::ffi::c_int <= c && c <= 0x39 as std::ffi::c_int)
                        as std::ffi::c_int
                } else {
                    xmlCharInRange(c as std::ffi::c_uint, &xmlIsDigitGroup)
                }) != 0
                || c == '.' as i32
                || c == '-' as i32
                || c == '_' as i32
                || c == ':' as i32
                || (if c < 0x100 as std::ffi::c_int {
                    0 as std::ffi::c_int
                } else {
                    xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
                }) != 0
                || (if c < 0x100 as std::ffi::c_int {
                    (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
                } else {
                    xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
                }) != 0)
        {
            let fresh53 = count;
            count = count + 1;
            if fresh53 > XML_PARSER_CHUNK_SIZE {
                count = 0 as std::ffi::c_int;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *const xmlChar;
                }
            }
            len += l;
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
            c = xmlCurrentChar(ctxt, &mut l);
        }
    }
    if len > XML_MAX_NAME_LENGTH
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NAME_TOO_LONG,
            b"Name\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    if (((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long)
        < len as std::ffi::c_long
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"unexpected change of input buffer\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32
        && *((*(*ctxt).input).cur).offset(-(1 as std::ffi::c_int) as isize) as std::ffi::c_int
            == '\r' as i32
    {
        return xmlDictLookup(
            (*ctxt).dict,
            ((*(*ctxt).input).cur).offset(-((len + 1 as std::ffi::c_int) as isize)),
            len,
        );
    }
    return xmlDictLookup(
        (*ctxt).dict,
        ((*(*ctxt).input).cur).offset(-(len as isize)),
        len,
    );
}
#[no_mangle]
#[c2rust::src_loc = "3286:1"]
pub unsafe extern "C" fn xmlParseName(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    in_0 = (*(*ctxt).input).cur;
    if *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
        && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
        || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
        || *in_0 as std::ffi::c_int == '_' as i32
        || *in_0 as std::ffi::c_int == ':' as i32
    {
        in_0 = in_0.offset(1);
        in_0;
        while *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x30 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x39 as std::ffi::c_int
            || *in_0 as std::ffi::c_int == '_' as i32
            || *in_0 as std::ffi::c_int == '-' as i32
            || *in_0 as std::ffi::c_int == ':' as i32
            || *in_0 as std::ffi::c_int == '.' as i32
        {
            in_0 = in_0.offset(1);
            in_0;
        }
        if *in_0 as std::ffi::c_int > 0 as std::ffi::c_int
            && (*in_0 as std::ffi::c_int) < 0x80 as std::ffi::c_int
        {
            count = in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long as std::ffi::c_int;
            if count > XML_MAX_NAME_LENGTH
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_NAME_TOO_LONG,
                    b"Name\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as *const xmlChar;
            }
            ret = xmlDictLookup((*ctxt).dict, (*(*ctxt).input).cur, count);
            (*(*ctxt).input).cur = in_0;
            (*ctxt).nbChars += count as std::ffi::c_long;
            (*(*ctxt).input).col += count;
            if ret.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            }
            return ret;
        }
    }
    return xmlParseNameComplex(ctxt);
}
#[c2rust::src_loc = "3332:1"]
unsafe extern "C" fn xmlParseNCNameComplex(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut startPosition: size_t = 0 as size_t;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    startPosition =
        ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
    c = xmlCurrentChar(ctxt, &mut l);
    if c == ' ' as i32
        || c == '>' as i32
        || c == '/' as i32
        || (xmlIsNameStartChar(ctxt, c) == 0 || c == ':' as i32)
    {
        return 0 as *const xmlChar;
    }
    while c != ' ' as i32
        && c != '>' as i32
        && c != '/' as i32
        && (xmlIsNameChar(ctxt, c) != 0 && c != ':' as i32)
    {
        let fresh54 = count;
        count = count + 1;
        if fresh54 > XML_PARSER_CHUNK_SIZE {
            if len > XML_MAX_NAME_LENGTH
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_NAME_TOO_LONG,
                    b"NCName\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as *const xmlChar;
            }
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return 0 as *const xmlChar;
            }
        }
        len += l;
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        c = xmlCurrentChar(ctxt, &mut l);
        if c == 0 as std::ffi::c_int {
            count = 0 as std::ffi::c_int;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(-(l as isize));
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return 0 as *const xmlChar;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
            c = xmlCurrentChar(ctxt, &mut l);
        }
    }
    if len > XML_MAX_NAME_LENGTH
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NAME_TOO_LONG,
            b"NCName\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    return xmlDictLookup(
        (*ctxt).dict,
        ((*(*ctxt).input).base).offset(startPosition as isize),
        len,
    );
}
#[c2rust::src_loc = "3408:1"]
unsafe extern "C" fn xmlParseNCName(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut e: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    in_0 = (*(*ctxt).input).cur;
    e = (*(*ctxt).input).end;
    if (*in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
        && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
        || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
        || *in_0 as std::ffi::c_int == '_' as i32)
        && in_0 < e
    {
        in_0 = in_0.offset(1);
        in_0;
        while (*in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x30 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x39 as std::ffi::c_int
            || *in_0 as std::ffi::c_int == '_' as i32
            || *in_0 as std::ffi::c_int == '-' as i32
            || *in_0 as std::ffi::c_int == '.' as i32)
            && in_0 < e
        {
            in_0 = in_0.offset(1);
            in_0;
        }
        if !(in_0 >= e) {
            if *in_0 as std::ffi::c_int > 0 as std::ffi::c_int
                && (*in_0 as std::ffi::c_int) < 0x80 as std::ffi::c_int
            {
                count =
                    in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long as std::ffi::c_int;
                if count > XML_MAX_NAME_LENGTH
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErr(
                        ctxt,
                        XML_ERR_NAME_TOO_LONG,
                        b"NCName\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *const xmlChar;
                }
                ret = xmlDictLookup((*ctxt).dict, (*(*ctxt).input).cur, count);
                (*(*ctxt).input).cur = in_0;
                (*ctxt).nbChars += count as std::ffi::c_long;
                (*(*ctxt).input).col += count;
                if ret.is_null() {
                    xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                }
                return ret;
            }
        }
    }
    return xmlParseNCNameComplex(ctxt);
}
#[c2rust::src_loc = "3467:1"]
unsafe extern "C" fn xmlParseNameAndCompare(
    mut ctxt: xmlParserCtxtPtr,
    mut other: *const xmlChar,
) -> *const xmlChar {
    let mut cmp: *const xmlChar = other;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    in_0 = (*(*ctxt).input).cur;
    while *in_0 as std::ffi::c_int != 0 as std::ffi::c_int
        && *in_0 as std::ffi::c_int == *cmp as std::ffi::c_int
    {
        in_0 = in_0.offset(1);
        in_0;
        cmp = cmp.offset(1);
        cmp;
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
    }
    if *cmp as std::ffi::c_int == 0 as std::ffi::c_int
        && (*in_0 as std::ffi::c_int == '>' as i32
            || (*in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *in_0 as std::ffi::c_int
                    && *in_0 as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int))
    {
        (*(*ctxt).input).cur = in_0;
        return 1 as std::ffi::c_int as *const xmlChar;
    }
    ret = xmlParseName(ctxt);
    if ret == other {
        return 1 as std::ffi::c_int as *const xmlChar;
    }
    return ret;
}
#[c2rust::src_loc = "3515:1"]
unsafe extern "C" fn xmlParseStringName(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *mut *const xmlChar,
) -> *mut xmlChar {
    let mut buf: [xmlChar; 105] = [0; 105];
    let mut cur: *const xmlChar = *str;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    c = xmlStringCurrentChar(ctxt, cur, &mut l);
    if xmlIsNameStartChar(ctxt, c) == 0 {
        return 0 as *mut xmlChar;
    }
    if l == 1 as std::ffi::c_int {
        let fresh55 = len;
        len = len + 1;
        buf[fresh55 as usize] = c as xmlChar;
    } else {
        len += xmlCopyCharMultiByte(&mut *buf.as_mut_ptr().offset(len as isize), c);
    }
    cur = cur.offset(l as isize);
    c = xmlStringCurrentChar(ctxt, cur, &mut l);
    while xmlIsNameChar(ctxt, c) != 0 {
        if l == 1 as std::ffi::c_int {
            let fresh56 = len;
            len = len + 1;
            buf[fresh56 as usize] = c as xmlChar;
        } else {
            len += xmlCopyCharMultiByte(&mut *buf.as_mut_ptr().offset(len as isize), c);
        }
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(ctxt, cur, &mut l);
        if len >= XML_MAX_NAMELEN {
            let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
            let mut max: std::ffi::c_int = len * 2 as std::ffi::c_int;
            buffer = xmlMallocAtomic.expect("non-null function pointer")(
                (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buffer.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return 0 as *mut xmlChar;
            }
            memcpy(
                buffer as *mut std::ffi::c_void,
                buf.as_mut_ptr() as *const std::ffi::c_void,
                len as size_t,
            );
            while xmlIsNameChar(ctxt, c) != 0 {
                if len + 10 as std::ffi::c_int > max {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    if len > XML_MAX_NAME_LENGTH
                        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        xmlFatalErr(
                            ctxt,
                            XML_ERR_NAME_TOO_LONG,
                            b"NCName\0" as *const u8 as *const std::ffi::c_char,
                        );
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    max *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    buffer = tmp;
                }
                if l == 1 as std::ffi::c_int {
                    let fresh57 = len;
                    len = len + 1;
                    *buffer.offset(fresh57 as isize) = c as xmlChar;
                } else {
                    len += xmlCopyCharMultiByte(&mut *buffer.offset(len as isize), c);
                }
                cur = cur.offset(l as isize);
                c = xmlStringCurrentChar(ctxt, cur, &mut l);
            }
            *buffer.offset(len as isize) = 0 as xmlChar;
            *str = cur;
            return buffer;
        }
    }
    if len > XML_MAX_NAME_LENGTH
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NAME_TOO_LONG,
            b"NCName\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    *str = cur;
    return xmlStrndup(buf.as_mut_ptr(), len);
}
#[no_mangle]
#[c2rust::src_loc = "3603:1"]
pub unsafe extern "C" fn xmlParseNmtoken(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut buf: [xmlChar; 105] = [0; 105];
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    c = xmlCurrentChar(ctxt, &mut l);
    while xmlIsNameChar(ctxt, c) != 0 {
        let fresh58 = count;
        count = count + 1;
        if fresh58 > XML_PARSER_CHUNK_SIZE {
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
        }
        if l == 1 as std::ffi::c_int {
            let fresh59 = len;
            len = len + 1;
            buf[fresh59 as usize] = c as xmlChar;
        } else {
            len += xmlCopyCharMultiByte(&mut *buf.as_mut_ptr().offset(len as isize), c);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        c = xmlCurrentChar(ctxt, &mut l);
        if c == 0 as std::ffi::c_int {
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return 0 as *mut xmlChar;
            }
            c = xmlCurrentChar(ctxt, &mut l);
        }
        if len >= XML_MAX_NAMELEN {
            let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
            let mut max: std::ffi::c_int = len * 2 as std::ffi::c_int;
            buffer = xmlMallocAtomic.expect("non-null function pointer")(
                (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buffer.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return 0 as *mut xmlChar;
            }
            memcpy(
                buffer as *mut std::ffi::c_void,
                buf.as_mut_ptr() as *const std::ffi::c_void,
                len as size_t,
            );
            while xmlIsNameChar(ctxt, c) != 0 {
                let fresh60 = count;
                count = count + 1;
                if fresh60 > XML_PARSER_CHUNK_SIZE {
                    count = 0 as std::ffi::c_int;
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlGROW(ctxt);
                    }
                    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                }
                if len + 10 as std::ffi::c_int > max {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    if max > XML_MAX_NAME_LENGTH
                        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        xmlFatalErr(
                            ctxt,
                            XML_ERR_NAME_TOO_LONG,
                            b"NmToken\0" as *const u8 as *const std::ffi::c_char,
                        );
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    max *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    buffer = tmp;
                }
                if l == 1 as std::ffi::c_int {
                    let fresh61 = len;
                    len = len + 1;
                    *buffer.offset(fresh61 as isize) = c as xmlChar;
                } else {
                    len += xmlCopyCharMultiByte(&mut *buffer.offset(len as isize), c);
                }
                if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                } else {
                    (*(*ctxt).input).col += 1;
                    (*(*ctxt).input).col;
                }
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                c = xmlCurrentChar(ctxt, &mut l);
            }
            *buffer.offset(len as isize) = 0 as xmlChar;
            return buffer;
        }
    }
    if len == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    if len > XML_MAX_NAME_LENGTH
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NAME_TOO_LONG,
            b"NmToken\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    return xmlStrndup(buf.as_mut_ptr(), len);
}
#[no_mangle]
#[c2rust::src_loc = "3707:1"]
pub unsafe extern "C" fn xmlParseEntityValue(
    mut ctxt: xmlParserCtxtPtr,
    mut orig: *mut *mut xmlChar,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 100 as std::ffi::c_int;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut stop: xmlChar = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        stop = '"' as i32 as xmlChar;
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        stop = '\'' as i32 as xmlChar;
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_ENTITY_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    (*ctxt).instate = XML_PARSER_ENTITY_VALUE;
    input = (*ctxt).input;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if !((*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int) {
        xmlNextChar(ctxt);
        c = xmlCurrentChar(ctxt, &mut l);
        loop {
            if !((if c < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                    || c == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= c) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= c && c <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= c && c <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= c && c <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            }) != 0
                && (c != stop as std::ffi::c_int || (*ctxt).input != input)
                && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int)
            {
                current_block = 7226443171521532240;
                break;
            }
            if len + 5 as std::ffi::c_int >= size {
                let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                size *= 2 as std::ffi::c_int;
                tmp = xmlRealloc.expect("non-null function pointer")(
                    buf as *mut std::ffi::c_void,
                    (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                ) as *mut xmlChar;
                if tmp.is_null() {
                    xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                    current_block = 12230299656749584388;
                    break;
                } else {
                    buf = tmp;
                }
            }
            if l == 1 as std::ffi::c_int {
                let fresh62 = len;
                len = len + 1;
                *buf.offset(fresh62 as isize) = c as xmlChar;
            } else {
                len += xmlCopyCharMultiByte(&mut *buf.offset(len as isize), c);
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            c = xmlCurrentChar(ctxt, &mut l);
            if c == 0 as std::ffi::c_int {
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                c = xmlCurrentChar(ctxt, &mut l);
            }
        }
        match current_block {
            12230299656749584388 => {}
            _ => {
                *buf.offset(len as isize) = 0 as xmlChar;
                if !((*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int) {
                    if c != stop as std::ffi::c_int {
                        xmlFatalErr(
                            ctxt,
                            XML_ERR_ENTITY_NOT_FINISHED,
                            0 as *const std::ffi::c_char,
                        );
                    } else {
                        xmlNextChar(ctxt);
                        cur = buf;
                        loop {
                            if !(*cur as std::ffi::c_int != 0 as std::ffi::c_int) {
                                current_block = 2116367355679836638;
                                break;
                            }
                            if *cur as std::ffi::c_int == '%' as i32
                                || *cur as std::ffi::c_int == '&' as i32
                                    && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                        != '#' as i32
                            {
                                let mut name: *mut xmlChar = 0 as *mut xmlChar;
                                let mut tmp_0: xmlChar = *cur;
                                let mut nameOk: std::ffi::c_int = 0 as std::ffi::c_int;
                                cur = cur.offset(1);
                                cur;
                                name = xmlParseStringName(ctxt, &mut cur);
                                if !name.is_null() {
                                    nameOk = 1 as std::ffi::c_int;
                                    xmlFree.expect("non-null function pointer")(
                                        name as *mut std::ffi::c_void,
                                    );
                                }
                                if nameOk == 0 as std::ffi::c_int
                                    || *cur as std::ffi::c_int != ';' as i32
                                {
                                    xmlFatalErrMsgInt(
                                        ctxt,
                                        XML_ERR_ENTITY_CHAR_ERROR,
                                        b"EntityValue: '%c' forbidden except for entities references\n\0"
                                            as *const u8 as *const std::ffi::c_char,
                                        tmp_0 as std::ffi::c_int,
                                    );
                                    current_block = 12230299656749584388;
                                    break;
                                } else if tmp_0 as std::ffi::c_int == '%' as i32
                                    && (*ctxt).inSubset == 1 as std::ffi::c_int
                                    && (*ctxt).inputNr == 1 as std::ffi::c_int
                                {
                                    xmlFatalErr(
                                        ctxt,
                                        XML_ERR_ENTITY_PE_INTERNAL,
                                        0 as *const std::ffi::c_char,
                                    );
                                    current_block = 12230299656749584388;
                                    break;
                                } else if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                                    current_block = 2116367355679836638;
                                    break;
                                }
                            }
                            cur = cur.offset(1);
                            cur;
                        }
                        match current_block {
                            12230299656749584388 => {}
                            _ => {
                                (*ctxt).depth += 1;
                                (*ctxt).depth;
                                ret = xmlStringDecodeEntities(
                                    ctxt,
                                    buf,
                                    XML_SUBSTITUTE_PEREF,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                );
                                (*ctxt).depth -= 1;
                                (*ctxt).depth;
                                if !orig.is_null() {
                                    *orig = buf;
                                    buf = 0 as *mut xmlChar;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if !buf.is_null() {
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "3852:1"]
unsafe extern "C" fn xmlParseAttValueComplex(
    mut ctxt: xmlParserCtxtPtr,
    mut attlen: *mut std::ffi::c_int,
    mut normalize: std::ffi::c_int,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut limit: xmlChar = 0 as xmlChar;
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut rep: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: size_t = 0 as size_t;
    let mut buf_size: size_t = 0 as size_t;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut in_space: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut current: *mut xmlChar = 0 as *mut xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    if *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == '"' as i32
    {
        (*ctxt).instate = XML_PARSER_ATTRIBUTE_VALUE;
        limit = '"' as i32 as xmlChar;
        xmlNextChar(ctxt);
    } else if *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == '\'' as i32
    {
        limit = '\'' as i32 as xmlChar;
        (*ctxt).instate = XML_PARSER_ATTRIBUTE_VALUE;
        xmlNextChar(ctxt);
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_ATTRIBUTE_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    buf_size = 100 as size_t;
    buf = xmlMallocAtomic.expect("non-null function pointer")(buf_size) as *mut xmlChar;
    if buf.is_null() {
        current_block = 17064020074014675763;
    } else {
        c = xmlCurrentChar(ctxt, &mut l);
        's_77: loop {
            if !(*((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                != limit as std::ffi::c_int
                && (if c < 0x100 as std::ffi::c_int {
                    (0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                        || c == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= c) as std::ffi::c_int
                } else {
                    (0x100 as std::ffi::c_int <= c && c <= 0xd7ff as std::ffi::c_int
                        || 0xe000 as std::ffi::c_int <= c && c <= 0xfffd as std::ffi::c_int
                        || 0x10000 as std::ffi::c_int <= c && c <= 0x10ffff as std::ffi::c_int)
                        as std::ffi::c_int
                }) != 0
                && c != '<' as i32
                && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int)
            {
                current_block = 3640574680223420878;
                break;
            }
            if len > 10000000 as size_t
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ATTRIBUTE_NOT_FINISHED,
                    b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                );
                current_block = 17064020074014675763;
                break;
            } else {
                if c == 0 as std::ffi::c_int {
                    current_block = 3640574680223420878;
                    break;
                }
                if c == '&' as i32 {
                    in_space = 0 as std::ffi::c_int;
                    if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '#' as i32
                    {
                        let mut val: std::ffi::c_int = xmlParseCharRef(ctxt);
                        if val == '&' as i32 {
                            if (*ctxt).replaceEntities != 0 {
                                if len.wrapping_add(10 as size_t) > buf_size {
                                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                                    let mut new_size: size_t = buf_size
                                        .wrapping_mul(2 as size_t)
                                        .wrapping_add(10 as size_t);
                                    if new_size < buf_size {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    tmp = xmlRealloc.expect("non-null function pointer")(
                                        buf as *mut std::ffi::c_void,
                                        new_size,
                                    ) as *mut xmlChar;
                                    if tmp.is_null() {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    buf = tmp;
                                    buf_size = new_size;
                                }
                                let fresh63 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh63 as isize) = '&' as i32 as xmlChar;
                            } else {
                                if len.wrapping_add(10 as size_t) > buf_size {
                                    let mut tmp_0: *mut xmlChar = 0 as *mut xmlChar;
                                    let mut new_size_0: size_t = buf_size
                                        .wrapping_mul(2 as size_t)
                                        .wrapping_add(10 as size_t);
                                    if new_size_0 < buf_size {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    tmp_0 = xmlRealloc.expect("non-null function pointer")(
                                        buf as *mut std::ffi::c_void,
                                        new_size_0,
                                    ) as *mut xmlChar;
                                    if tmp_0.is_null() {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    buf = tmp_0;
                                    buf_size = new_size_0;
                                }
                                let fresh64 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh64 as isize) = '&' as i32 as xmlChar;
                                let fresh65 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh65 as isize) = '#' as i32 as xmlChar;
                                let fresh66 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh66 as isize) = '3' as i32 as xmlChar;
                                let fresh67 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh67 as isize) = '8' as i32 as xmlChar;
                                let fresh68 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh68 as isize) = ';' as i32 as xmlChar;
                            }
                        } else if val != 0 as std::ffi::c_int {
                            if len.wrapping_add(10 as size_t) > buf_size {
                                let mut tmp_1: *mut xmlChar = 0 as *mut xmlChar;
                                let mut new_size_1: size_t = buf_size
                                    .wrapping_mul(2 as size_t)
                                    .wrapping_add(10 as size_t);
                                if new_size_1 < buf_size {
                                    current_block = 17064020074014675763;
                                    break;
                                }
                                tmp_1 = xmlRealloc.expect("non-null function pointer")(
                                    buf as *mut std::ffi::c_void,
                                    new_size_1,
                                ) as *mut xmlChar;
                                if tmp_1.is_null() {
                                    current_block = 17064020074014675763;
                                    break;
                                }
                                buf = tmp_1;
                                buf_size = new_size_1;
                            }
                            len = len.wrapping_add(xmlCopyChar(
                                0 as std::ffi::c_int,
                                &mut *buf.offset(len as isize),
                                val,
                            ) as size_t);
                        }
                    } else {
                        ent = xmlParseEntityRef(ctxt);
                        (*ctxt).nbentities = ((*ctxt).nbentities).wrapping_add(1);
                        (*ctxt).nbentities;
                        if !ent.is_null() {
                            (*ctxt).nbentities = ((*ctxt).nbentities)
                                .wrapping_add((*ent).owner as std::ffi::c_ulong);
                        }
                        if !ent.is_null()
                            && (*ent).etype as std::ffi::c_uint
                                == XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int
                                    as std::ffi::c_uint
                        {
                            if len.wrapping_add(10 as size_t) > buf_size {
                                let mut tmp_2: *mut xmlChar = 0 as *mut xmlChar;
                                let mut new_size_2: size_t = buf_size
                                    .wrapping_mul(2 as size_t)
                                    .wrapping_add(10 as size_t);
                                if new_size_2 < buf_size {
                                    current_block = 17064020074014675763;
                                    break;
                                }
                                tmp_2 = xmlRealloc.expect("non-null function pointer")(
                                    buf as *mut std::ffi::c_void,
                                    new_size_2,
                                ) as *mut xmlChar;
                                if tmp_2.is_null() {
                                    current_block = 17064020074014675763;
                                    break;
                                }
                                buf = tmp_2;
                                buf_size = new_size_2;
                            }
                            if (*ctxt).replaceEntities == 0 as std::ffi::c_int
                                && *((*ent).content).offset(0 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    == '&' as i32
                            {
                                let fresh69 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh69 as isize) = '&' as i32 as xmlChar;
                                let fresh70 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh70 as isize) = '#' as i32 as xmlChar;
                                let fresh71 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh71 as isize) = '3' as i32 as xmlChar;
                                let fresh72 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh72 as isize) = '8' as i32 as xmlChar;
                                let fresh73 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh73 as isize) = ';' as i32 as xmlChar;
                            } else {
                                let fresh74 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh74 as isize) =
                                    *((*ent).content).offset(0 as std::ffi::c_int as isize);
                            }
                        } else if !ent.is_null() && (*ctxt).replaceEntities != 0 as std::ffi::c_int
                        {
                            if (*ent).etype as std::ffi::c_uint
                                != XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int
                                    as std::ffi::c_uint
                            {
                                (*ctxt).depth += 1;
                                (*ctxt).depth;
                                rep = xmlStringDecodeEntities(
                                    ctxt,
                                    (*ent).content,
                                    XML_SUBSTITUTE_REF,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                );
                                (*ctxt).depth -= 1;
                                (*ctxt).depth;
                                if !rep.is_null() {
                                    current = rep;
                                    while *current as std::ffi::c_int != 0 as std::ffi::c_int {
                                        if *current as std::ffi::c_int == 0xd as std::ffi::c_int
                                            || *current as std::ffi::c_int == 0xa as std::ffi::c_int
                                            || *current as std::ffi::c_int == 0x9 as std::ffi::c_int
                                        {
                                            let fresh75 = len;
                                            len = len.wrapping_add(1);
                                            *buf.offset(fresh75 as isize) = 0x20 as xmlChar;
                                            current = current.offset(1);
                                            current;
                                        } else {
                                            let fresh76 = current;
                                            current = current.offset(1);
                                            let fresh77 = len;
                                            len = len.wrapping_add(1);
                                            *buf.offset(fresh77 as isize) = *fresh76;
                                        }
                                        if !(len.wrapping_add(10 as size_t) > buf_size) {
                                            continue;
                                        }
                                        let mut tmp_3: *mut xmlChar = 0 as *mut xmlChar;
                                        let mut new_size_3: size_t = buf_size
                                            .wrapping_mul(2 as size_t)
                                            .wrapping_add(10 as size_t);
                                        if new_size_3 < buf_size {
                                            current_block = 17064020074014675763;
                                            break 's_77;
                                        }
                                        tmp_3 = xmlRealloc.expect("non-null function pointer")(
                                            buf as *mut std::ffi::c_void,
                                            new_size_3,
                                        )
                                            as *mut xmlChar;
                                        if tmp_3.is_null() {
                                            current_block = 17064020074014675763;
                                            break 's_77;
                                        }
                                        buf = tmp_3;
                                        buf_size = new_size_3;
                                    }
                                    xmlFree.expect("non-null function pointer")(
                                        rep as *mut std::ffi::c_void,
                                    );
                                    rep = 0 as *mut xmlChar;
                                }
                            } else {
                                if len.wrapping_add(10 as size_t) > buf_size {
                                    let mut tmp_4: *mut xmlChar = 0 as *mut xmlChar;
                                    let mut new_size_4: size_t = buf_size
                                        .wrapping_mul(2 as size_t)
                                        .wrapping_add(10 as size_t);
                                    if new_size_4 < buf_size {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    tmp_4 = xmlRealloc.expect("non-null function pointer")(
                                        buf as *mut std::ffi::c_void,
                                        new_size_4,
                                    ) as *mut xmlChar;
                                    if tmp_4.is_null() {
                                        current_block = 17064020074014675763;
                                        break;
                                    }
                                    buf = tmp_4;
                                    buf_size = new_size_4;
                                }
                                if !((*ent).content).is_null() {
                                    let fresh78 = len;
                                    len = len.wrapping_add(1);
                                    *buf.offset(fresh78 as isize) =
                                        *((*ent).content).offset(0 as std::ffi::c_int as isize);
                                }
                            }
                        } else if !ent.is_null() {
                            let mut i: std::ffi::c_int = xmlStrlen((*ent).name);
                            let mut cur: *const xmlChar = (*ent).name;
                            if (*ent).etype as std::ffi::c_uint
                                != XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int
                                    as std::ffi::c_uint
                                && !((*ent).content).is_null()
                                && (*ent).checked == 0 as std::ffi::c_int
                            {
                                let mut oldnbent: std::ffi::c_ulong = (*ctxt).nbentities;
                                (*ctxt).depth += 1;
                                (*ctxt).depth;
                                rep = xmlStringDecodeEntities(
                                    ctxt,
                                    (*ent).content,
                                    XML_SUBSTITUTE_REF,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                );
                                (*ctxt).depth -= 1;
                                (*ctxt).depth;
                                (*ent).checked = ((*ctxt).nbentities)
                                    .wrapping_sub(oldnbent)
                                    .wrapping_add(1 as std::ffi::c_ulong)
                                    .wrapping_mul(2 as std::ffi::c_ulong)
                                    as std::ffi::c_int;
                                if !rep.is_null() {
                                    if !(xmlStrchr(rep, '<' as i32 as xmlChar)).is_null() {
                                        (*ent).checked |= 1 as std::ffi::c_int;
                                    }
                                    xmlFree.expect("non-null function pointer")(
                                        rep as *mut std::ffi::c_void,
                                    );
                                    rep = 0 as *mut xmlChar;
                                } else {
                                    *((*ent).content).offset(0 as std::ffi::c_int as isize) =
                                        0 as xmlChar;
                                }
                            }
                            let fresh79 = len;
                            len = len.wrapping_add(1);
                            *buf.offset(fresh79 as isize) = '&' as i32 as xmlChar;
                            while len.wrapping_add(i as size_t).wrapping_add(10 as size_t)
                                > buf_size
                            {
                                let mut tmp_5: *mut xmlChar = 0 as *mut xmlChar;
                                let mut new_size_5: size_t = buf_size
                                    .wrapping_mul(2 as size_t)
                                    .wrapping_add(i as size_t)
                                    .wrapping_add(10 as size_t);
                                if new_size_5 < buf_size {
                                    current_block = 17064020074014675763;
                                    break 's_77;
                                }
                                tmp_5 = xmlRealloc.expect("non-null function pointer")(
                                    buf as *mut std::ffi::c_void,
                                    new_size_5,
                                ) as *mut xmlChar;
                                if tmp_5.is_null() {
                                    current_block = 17064020074014675763;
                                    break 's_77;
                                }
                                buf = tmp_5;
                                buf_size = new_size_5;
                            }
                            while i > 0 as std::ffi::c_int {
                                let fresh80 = cur;
                                cur = cur.offset(1);
                                let fresh81 = len;
                                len = len.wrapping_add(1);
                                *buf.offset(fresh81 as isize) = *fresh80;
                                i -= 1;
                                i;
                            }
                            let fresh82 = len;
                            len = len.wrapping_add(1);
                            *buf.offset(fresh82 as isize) = ';' as i32 as xmlChar;
                        }
                    }
                } else {
                    if c == 0x20 as std::ffi::c_int
                        || c == 0xd as std::ffi::c_int
                        || c == 0xa as std::ffi::c_int
                        || c == 0x9 as std::ffi::c_int
                    {
                        if len != 0 as size_t || normalize == 0 {
                            if normalize == 0 || in_space == 0 {
                                if l == 1 as std::ffi::c_int {
                                    let fresh83 = len;
                                    len = len.wrapping_add(1);
                                    *buf.offset(fresh83 as isize) =
                                        0x20 as std::ffi::c_int as xmlChar;
                                } else {
                                    len = len.wrapping_add(xmlCopyCharMultiByte(
                                        &mut *buf.offset(len as isize),
                                        0x20 as std::ffi::c_int,
                                    )
                                        as size_t);
                                }
                                while len.wrapping_add(10 as size_t) > buf_size {
                                    let mut tmp_6: *mut xmlChar = 0 as *mut xmlChar;
                                    let mut new_size_6: size_t = buf_size
                                        .wrapping_mul(2 as size_t)
                                        .wrapping_add(10 as size_t);
                                    if new_size_6 < buf_size {
                                        current_block = 17064020074014675763;
                                        break 's_77;
                                    }
                                    tmp_6 = xmlRealloc.expect("non-null function pointer")(
                                        buf as *mut std::ffi::c_void,
                                        new_size_6,
                                    ) as *mut xmlChar;
                                    if tmp_6.is_null() {
                                        current_block = 17064020074014675763;
                                        break 's_77;
                                    }
                                    buf = tmp_6;
                                    buf_size = new_size_6;
                                }
                            }
                            in_space = 1 as std::ffi::c_int;
                        }
                    } else {
                        in_space = 0 as std::ffi::c_int;
                        if l == 1 as std::ffi::c_int {
                            let fresh84 = len;
                            len = len.wrapping_add(1);
                            *buf.offset(fresh84 as isize) = c as xmlChar;
                        } else {
                            len = len.wrapping_add(xmlCopyCharMultiByte(
                                &mut *buf.offset(len as isize),
                                c,
                            ) as size_t);
                        }
                        if len.wrapping_add(10 as size_t) > buf_size {
                            let mut tmp_7: *mut xmlChar = 0 as *mut xmlChar;
                            let mut new_size_7: size_t = buf_size
                                .wrapping_mul(2 as size_t)
                                .wrapping_add(10 as size_t);
                            if new_size_7 < buf_size {
                                current_block = 17064020074014675763;
                                break;
                            }
                            tmp_7 = xmlRealloc.expect("non-null function pointer")(
                                buf as *mut std::ffi::c_void,
                                new_size_7,
                            ) as *mut xmlChar;
                            if tmp_7.is_null() {
                                current_block = 17064020074014675763;
                                break;
                            }
                            buf = tmp_7;
                            buf_size = new_size_7;
                        }
                    }
                    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                        (*(*ctxt).input).line += 1;
                        (*(*ctxt).input).line;
                        (*(*ctxt).input).col = 1 as std::ffi::c_int;
                    } else {
                        (*(*ctxt).input).col += 1;
                        (*(*ctxt).input).col;
                    }
                    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                }
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                c = xmlCurrentChar(ctxt, &mut l);
            }
        }
        match current_block {
            17064020074014675763 => {}
            _ => {
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    current_block = 9327003745679148527;
                } else {
                    if in_space != 0 && normalize != 0 {
                        while len > 0 as size_t
                            && *buf.offset(len.wrapping_sub(1 as size_t) as isize)
                                as std::ffi::c_int
                                == 0x20 as std::ffi::c_int
                        {
                            len = len.wrapping_sub(1);
                            len;
                        }
                    }
                    *buf.offset(len as isize) = 0 as xmlChar;
                    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32 {
                        xmlFatalErr(ctxt, XML_ERR_LT_IN_ATTRIBUTE, 0 as *const std::ffi::c_char);
                    } else if *(*(*ctxt).input).cur as std::ffi::c_int != limit as std::ffi::c_int {
                        if c != 0 as std::ffi::c_int
                            && (if c < 0x100 as std::ffi::c_int {
                                (0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                                    || c == 0xd as std::ffi::c_int
                                    || 0x20 as std::ffi::c_int <= c)
                                    as std::ffi::c_int
                            } else {
                                (0x100 as std::ffi::c_int <= c && c <= 0xd7ff as std::ffi::c_int
                                    || 0xe000 as std::ffi::c_int <= c
                                        && c <= 0xfffd as std::ffi::c_int
                                    || 0x10000 as std::ffi::c_int <= c
                                        && c <= 0x10ffff as std::ffi::c_int)
                                    as std::ffi::c_int
                            }) == 0
                        {
                            xmlFatalErrMsg(
                                ctxt,
                                XML_ERR_INVALID_CHAR,
                                b"invalid character in attribute value\n\0" as *const u8
                                    as *const std::ffi::c_char,
                            );
                        } else {
                            xmlFatalErrMsg(
                                ctxt,
                                XML_ERR_ATTRIBUTE_NOT_FINISHED,
                                b"AttValue: ' expected\n\0" as *const u8 as *const std::ffi::c_char,
                            );
                        }
                    } else {
                        xmlNextChar(ctxt);
                    }
                    if len >= 2147483647 as size_t {
                        xmlFatalErrMsg(
                            ctxt,
                            XML_ERR_ATTRIBUTE_NOT_FINISHED,
                            b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    } else {
                        if !attlen.is_null() {
                            *attlen = len as std::ffi::c_int;
                        }
                        return buf;
                    }
                    current_block = 17064020074014675763;
                }
            }
        }
    }
    match current_block {
        17064020074014675763 => {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        }
        _ => {}
    }
    if !buf.is_null() {
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
    }
    if !rep.is_null() {
        xmlFree.expect("non-null function pointer")(rep as *mut std::ffi::c_void);
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "4123:1"]
pub unsafe extern "C" fn xmlParseAttValue(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlParseAttValueInternal(
        ctxt,
        0 as *mut std::ffi::c_int,
        0 as *mut std::ffi::c_int,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4140:1"]
pub unsafe extern "C" fn xmlParseSystemLiteral(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 100 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut stop: xmlChar = 0;
    let mut state: std::ffi::c_int = (*ctxt).instate as std::ffi::c_int;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        xmlNextChar(ctxt);
        stop = '"' as i32 as xmlChar;
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        xmlNextChar(ctxt);
        stop = '\'' as i32 as xmlChar;
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_LITERAL_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    (*ctxt).instate = XML_PARSER_SYSTEM_LITERAL;
    cur = xmlCurrentChar(ctxt, &mut l);
    while (if cur < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
            || cur == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    }) != 0
        && cur != stop as std::ffi::c_int
    {
        if len + 5 as std::ffi::c_int >= size {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            if size > XML_MAX_NAME_LENGTH
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_NAME_TOO_LONG,
                    b"SystemLiteral\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                (*ctxt).instate = state as xmlParserInputState;
                return 0 as *mut xmlChar;
            }
            size *= 2 as std::ffi::c_int;
            tmp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if tmp.is_null() {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                (*ctxt).instate = state as xmlParserInputState;
                return 0 as *mut xmlChar;
            }
            buf = tmp;
        }
        count += 1;
        count;
        if count > 50 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            count = 0 as std::ffi::c_int;
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
        }
        if l == 1 as std::ffi::c_int {
            let fresh85 = len;
            len = len + 1;
            *buf.offset(fresh85 as isize) = cur as xmlChar;
        } else {
            len += xmlCopyCharMultiByte(&mut *buf.offset(len as isize), cur);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        cur = xmlCurrentChar(ctxt, &mut l);
        if cur == 0 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                    > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            {
                xmlSHRINK(ctxt);
            }
            cur = xmlCurrentChar(ctxt, &mut l);
        }
    }
    *buf.offset(len as isize) = 0 as xmlChar;
    (*ctxt).instate = state as xmlParserInputState;
    if if cur < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
            || cur == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } == 0
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_LITERAL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
    } else {
        xmlNextChar(ctxt);
    }
    return buf;
}
#[no_mangle]
#[c2rust::src_loc = "4229:1"]
pub unsafe extern "C" fn xmlParsePubidLiteral(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 100 as std::ffi::c_int;
    let mut cur: xmlChar = 0;
    let mut stop: xmlChar = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldstate: xmlParserInputState = (*ctxt).instate;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        xmlNextChar(ctxt);
        stop = '"' as i32 as xmlChar;
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        xmlNextChar(ctxt);
        stop = '\'' as i32 as xmlChar;
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_LITERAL_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    (*ctxt).instate = XML_PARSER_PUBLIC_LITERAL;
    cur = *(*(*ctxt).input).cur;
    while xmlIsPubidChar_tab[cur as usize] as std::ffi::c_int != 0
        && cur as std::ffi::c_int != stop as std::ffi::c_int
    {
        if len + 1 as std::ffi::c_int >= size {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            if size > XML_MAX_NAME_LENGTH
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_NAME_TOO_LONG,
                    b"Public ID\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            size *= 2 as std::ffi::c_int;
            tmp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if tmp.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            buf = tmp;
        }
        let fresh86 = len;
        len = len + 1;
        *buf.offset(fresh86 as isize) = cur;
        count += 1;
        count;
        if count > 50 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            count = 0 as std::ffi::c_int;
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
        }
        xmlNextChar(ctxt);
        cur = *(*(*ctxt).input).cur;
        if cur as std::ffi::c_int == 0 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                    > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            {
                xmlSHRINK(ctxt);
            }
            cur = *(*(*ctxt).input).cur;
        }
    }
    *buf.offset(len as isize) = 0 as xmlChar;
    if cur as std::ffi::c_int != stop as std::ffi::c_int {
        xmlFatalErr(
            ctxt,
            XML_ERR_LITERAL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
    } else {
        xmlNextChar(ctxt);
    }
    (*ctxt).instate = oldstate;
    return buf;
}
#[c2rust::src_loc = "4309:28"]
static mut test_char_data: [std::ffi::c_uchar; 256] = [
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x9 as std::ffi::c_int as std::ffi::c_uchar,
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
    0x20 as std::ffi::c_int as std::ffi::c_uchar,
    0x21 as std::ffi::c_int as std::ffi::c_uchar,
    0x22 as std::ffi::c_int as std::ffi::c_uchar,
    0x23 as std::ffi::c_int as std::ffi::c_uchar,
    0x24 as std::ffi::c_int as std::ffi::c_uchar,
    0x25 as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x27 as std::ffi::c_int as std::ffi::c_uchar,
    0x28 as std::ffi::c_int as std::ffi::c_uchar,
    0x29 as std::ffi::c_int as std::ffi::c_uchar,
    0x2a as std::ffi::c_int as std::ffi::c_uchar,
    0x2b as std::ffi::c_int as std::ffi::c_uchar,
    0x2c as std::ffi::c_int as std::ffi::c_uchar,
    0x2d as std::ffi::c_int as std::ffi::c_uchar,
    0x2e as std::ffi::c_int as std::ffi::c_uchar,
    0x2f as std::ffi::c_int as std::ffi::c_uchar,
    0x30 as std::ffi::c_int as std::ffi::c_uchar,
    0x31 as std::ffi::c_int as std::ffi::c_uchar,
    0x32 as std::ffi::c_int as std::ffi::c_uchar,
    0x33 as std::ffi::c_int as std::ffi::c_uchar,
    0x34 as std::ffi::c_int as std::ffi::c_uchar,
    0x35 as std::ffi::c_int as std::ffi::c_uchar,
    0x36 as std::ffi::c_int as std::ffi::c_uchar,
    0x37 as std::ffi::c_int as std::ffi::c_uchar,
    0x38 as std::ffi::c_int as std::ffi::c_uchar,
    0x39 as std::ffi::c_int as std::ffi::c_uchar,
    0x3a as std::ffi::c_int as std::ffi::c_uchar,
    0x3b as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x3d as std::ffi::c_int as std::ffi::c_uchar,
    0x3e as std::ffi::c_int as std::ffi::c_uchar,
    0x3f as std::ffi::c_int as std::ffi::c_uchar,
    0x40 as std::ffi::c_int as std::ffi::c_uchar,
    0x41 as std::ffi::c_int as std::ffi::c_uchar,
    0x42 as std::ffi::c_int as std::ffi::c_uchar,
    0x43 as std::ffi::c_int as std::ffi::c_uchar,
    0x44 as std::ffi::c_int as std::ffi::c_uchar,
    0x45 as std::ffi::c_int as std::ffi::c_uchar,
    0x46 as std::ffi::c_int as std::ffi::c_uchar,
    0x47 as std::ffi::c_int as std::ffi::c_uchar,
    0x48 as std::ffi::c_int as std::ffi::c_uchar,
    0x49 as std::ffi::c_int as std::ffi::c_uchar,
    0x4a as std::ffi::c_int as std::ffi::c_uchar,
    0x4b as std::ffi::c_int as std::ffi::c_uchar,
    0x4c as std::ffi::c_int as std::ffi::c_uchar,
    0x4d as std::ffi::c_int as std::ffi::c_uchar,
    0x4e as std::ffi::c_int as std::ffi::c_uchar,
    0x4f as std::ffi::c_int as std::ffi::c_uchar,
    0x50 as std::ffi::c_int as std::ffi::c_uchar,
    0x51 as std::ffi::c_int as std::ffi::c_uchar,
    0x52 as std::ffi::c_int as std::ffi::c_uchar,
    0x53 as std::ffi::c_int as std::ffi::c_uchar,
    0x54 as std::ffi::c_int as std::ffi::c_uchar,
    0x55 as std::ffi::c_int as std::ffi::c_uchar,
    0x56 as std::ffi::c_int as std::ffi::c_uchar,
    0x57 as std::ffi::c_int as std::ffi::c_uchar,
    0x58 as std::ffi::c_int as std::ffi::c_uchar,
    0x59 as std::ffi::c_int as std::ffi::c_uchar,
    0x5a as std::ffi::c_int as std::ffi::c_uchar,
    0x5b as std::ffi::c_int as std::ffi::c_uchar,
    0x5c as std::ffi::c_int as std::ffi::c_uchar,
    0 as std::ffi::c_int as std::ffi::c_uchar,
    0x5e as std::ffi::c_int as std::ffi::c_uchar,
    0x5f as std::ffi::c_int as std::ffi::c_uchar,
    0x60 as std::ffi::c_int as std::ffi::c_uchar,
    0x61 as std::ffi::c_int as std::ffi::c_uchar,
    0x62 as std::ffi::c_int as std::ffi::c_uchar,
    0x63 as std::ffi::c_int as std::ffi::c_uchar,
    0x64 as std::ffi::c_int as std::ffi::c_uchar,
    0x65 as std::ffi::c_int as std::ffi::c_uchar,
    0x66 as std::ffi::c_int as std::ffi::c_uchar,
    0x67 as std::ffi::c_int as std::ffi::c_uchar,
    0x68 as std::ffi::c_int as std::ffi::c_uchar,
    0x69 as std::ffi::c_int as std::ffi::c_uchar,
    0x6a as std::ffi::c_int as std::ffi::c_uchar,
    0x6b as std::ffi::c_int as std::ffi::c_uchar,
    0x6c as std::ffi::c_int as std::ffi::c_uchar,
    0x6d as std::ffi::c_int as std::ffi::c_uchar,
    0x6e as std::ffi::c_int as std::ffi::c_uchar,
    0x6f as std::ffi::c_int as std::ffi::c_uchar,
    0x70 as std::ffi::c_int as std::ffi::c_uchar,
    0x71 as std::ffi::c_int as std::ffi::c_uchar,
    0x72 as std::ffi::c_int as std::ffi::c_uchar,
    0x73 as std::ffi::c_int as std::ffi::c_uchar,
    0x74 as std::ffi::c_int as std::ffi::c_uchar,
    0x75 as std::ffi::c_int as std::ffi::c_uchar,
    0x76 as std::ffi::c_int as std::ffi::c_uchar,
    0x77 as std::ffi::c_int as std::ffi::c_uchar,
    0x78 as std::ffi::c_int as std::ffi::c_uchar,
    0x79 as std::ffi::c_int as std::ffi::c_uchar,
    0x7a as std::ffi::c_int as std::ffi::c_uchar,
    0x7b as std::ffi::c_int as std::ffi::c_uchar,
    0x7c as std::ffi::c_int as std::ffi::c_uchar,
    0x7d as std::ffi::c_int as std::ffi::c_uchar,
    0x7e as std::ffi::c_int as std::ffi::c_uchar,
    0x7f as std::ffi::c_int as std::ffi::c_uchar,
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
#[no_mangle]
#[c2rust::src_loc = "4360:1"]
pub unsafe extern "C" fn xmlParseCharData(mut ctxt: xmlParserCtxtPtr, mut cdata: std::ffi::c_int) {
    let mut current_block: u64;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut nbchar: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut line: std::ffi::c_int = (*(*ctxt).input).line;
    let mut col: std::ffi::c_int = (*(*ctxt).input).col;
    let mut ccol: std::ffi::c_int = 0;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if cdata == 0 {
        in_0 = (*(*ctxt).input).cur;
        loop {
            while *in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int {
                in_0 = in_0.offset(1);
                in_0;
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                loop {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                    in_0 = in_0.offset(1);
                    in_0;
                    if !(*in_0 as std::ffi::c_int == 0xa as std::ffi::c_int) {
                        break;
                    }
                }
            } else {
                if *in_0 as std::ffi::c_int == '<' as i32 {
                    nbchar = in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long
                        as std::ffi::c_int;
                    if nbchar > 0 as std::ffi::c_int {
                        let mut tmp: *const xmlChar = (*(*ctxt).input).cur;
                        (*(*ctxt).input).cur = in_0;
                        if !((*ctxt).sax).is_null()
                            && (*(*ctxt).sax).ignorableWhitespace != (*(*ctxt).sax).characters
                        {
                            if areBlanks(ctxt, tmp, nbchar, 1 as std::ffi::c_int) != 0 {
                                if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                                    ((*(*ctxt).sax).ignorableWhitespace)
                                        .expect("non-null function pointer")(
                                        (*ctxt).userData,
                                        tmp,
                                        nbchar,
                                    );
                                }
                            } else {
                                if ((*(*ctxt).sax).characters).is_some() {
                                    ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                        (*ctxt).userData,
                                        tmp,
                                        nbchar,
                                    );
                                }
                                if *(*ctxt).space == -(1 as std::ffi::c_int) {
                                    *(*ctxt).space = -(2 as std::ffi::c_int);
                                }
                            }
                        } else if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some()
                        {
                            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                (*ctxt).userData,
                                tmp,
                                nbchar,
                            );
                        }
                    }
                    return;
                }
                loop {
                    ccol = (*(*ctxt).input).col;
                    while test_char_data[*in_0 as usize] != 0 {
                        in_0 = in_0.offset(1);
                        in_0;
                        ccol += 1;
                        ccol;
                    }
                    (*(*ctxt).input).col = ccol;
                    if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                        loop {
                            (*(*ctxt).input).line += 1;
                            (*(*ctxt).input).line;
                            (*(*ctxt).input).col = 1 as std::ffi::c_int;
                            in_0 = in_0.offset(1);
                            in_0;
                            if !(*in_0 as std::ffi::c_int == 0xa as std::ffi::c_int) {
                                break;
                            }
                        }
                    } else {
                        if !(*in_0 as std::ffi::c_int == ']' as i32) {
                            break;
                        }
                        if *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            == ']' as i32
                            && *in_0.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                == '>' as i32
                        {
                            xmlFatalErr(
                                ctxt,
                                XML_ERR_MISPLACED_CDATA_END,
                                0 as *const std::ffi::c_char,
                            );
                            (*(*ctxt).input).cur = in_0.offset(1 as std::ffi::c_int as isize);
                            return;
                        }
                        in_0 = in_0.offset(1);
                        in_0;
                        (*(*ctxt).input).col += 1;
                        (*(*ctxt).input).col;
                    }
                }
                nbchar =
                    in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long as std::ffi::c_int;
                if nbchar > 0 as std::ffi::c_int {
                    if !((*ctxt).sax).is_null()
                        && (*(*ctxt).sax).ignorableWhitespace != (*(*ctxt).sax).characters
                        && (*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                                && *(*(*ctxt).input).cur as std::ffi::c_int
                                    <= 0xa as std::ffi::c_int
                            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
                    {
                        let mut tmp_0: *const xmlChar = (*(*ctxt).input).cur;
                        (*(*ctxt).input).cur = in_0;
                        if areBlanks(ctxt, tmp_0, nbchar, 0 as std::ffi::c_int) != 0 {
                            if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                                ((*(*ctxt).sax).ignorableWhitespace)
                                    .expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    tmp_0,
                                    nbchar,
                                );
                            }
                        } else {
                            if ((*(*ctxt).sax).characters).is_some() {
                                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    tmp_0,
                                    nbchar,
                                );
                            }
                            if *(*ctxt).space == -(1 as std::ffi::c_int) {
                                *(*ctxt).space = -(2 as std::ffi::c_int);
                            }
                        }
                        line = (*(*ctxt).input).line;
                        col = (*(*ctxt).input).col;
                    } else if !((*ctxt).sax).is_null() {
                        if ((*(*ctxt).sax).characters).is_some() {
                            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                (*ctxt).userData,
                                (*(*ctxt).input).cur,
                                nbchar,
                            );
                        }
                        line = (*(*ctxt).input).line;
                        col = (*(*ctxt).input).col;
                    }
                    if (*ctxt).instate as std::ffi::c_int != XML_PARSER_CONTENT as std::ffi::c_int {
                        return;
                    }
                }
                (*(*ctxt).input).cur = in_0;
                if *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int {
                    in_0 = in_0.offset(1);
                    in_0;
                    if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                        (*(*ctxt).input).cur = in_0;
                        in_0 = in_0.offset(1);
                        in_0;
                        (*(*ctxt).input).line += 1;
                        (*(*ctxt).input).line;
                        (*(*ctxt).input).col = 1 as std::ffi::c_int;
                        current_block = 6937071982253665452;
                    } else {
                        in_0 = in_0.offset(-1);
                        in_0;
                        current_block = 5854763015135596753;
                    }
                } else {
                    current_block = 5854763015135596753;
                }
                match current_block {
                    5854763015135596753 => {
                        if *in_0 as std::ffi::c_int == '<' as i32 {
                            return;
                        }
                        if *in_0 as std::ffi::c_int == '&' as i32 {
                            return;
                        }
                        if (*ctxt).progressive == 0 as std::ffi::c_int
                            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                                as std::ffi::c_long
                                > (2 as std::ffi::c_int * 250 as std::ffi::c_int)
                                    as std::ffi::c_long
                            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                as std::ffi::c_long)
                                < (2 as std::ffi::c_int * 250 as std::ffi::c_int)
                                    as std::ffi::c_long
                        {
                            xmlSHRINK(ctxt);
                        }
                        if (*ctxt).progressive == 0 as std::ffi::c_int
                            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                as std::ffi::c_long)
                                < 250 as std::ffi::c_long
                        {
                            xmlGROW(ctxt);
                        }
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            return;
                        }
                        in_0 = (*(*ctxt).input).cur;
                    }
                    _ => {}
                }
                if !(*in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
                    && *in_0 as std::ffi::c_int <= 0x7f as std::ffi::c_int
                    || *in_0 as std::ffi::c_int == 0x9 as std::ffi::c_int)
                {
                    break;
                }
            }
        }
        nbchar = 0 as std::ffi::c_int;
    }
    (*(*ctxt).input).line = line;
    (*(*ctxt).input).col = col;
    xmlParseCharDataComplex(ctxt, cdata);
}
#[c2rust::src_loc = "4511:1"]
unsafe extern "C" fn xmlParseCharDataComplex(
    mut ctxt: xmlParserCtxtPtr,
    mut cdata: std::ffi::c_int,
) {
    let mut buf: [xmlChar; 305] = [0; 305];
    let mut nbchar: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    cur = xmlCurrentChar(ctxt, &mut l);
    while cur != '<' as i32
        && cur != '&' as i32
        && (if cur < 0x100 as std::ffi::c_int {
            (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                || cur == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
        } else {
            (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
    {
        if cur == ']' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == ']' as i32
            && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == '>' as i32
        {
            if cdata != 0 {
                break;
            }
            xmlFatalErr(
                ctxt,
                XML_ERR_MISPLACED_CDATA_END,
                0 as *const std::ffi::c_char,
            );
        }
        if l == 1 as std::ffi::c_int {
            let fresh87 = nbchar;
            nbchar = nbchar + 1;
            buf[fresh87 as usize] = cur as xmlChar;
        } else {
            nbchar += xmlCopyCharMultiByte(&mut *buf.as_mut_ptr().offset(nbchar as isize), cur);
        }
        if nbchar >= 300 as std::ffi::c_int {
            buf[nbchar as usize] = 0 as xmlChar;
            if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
                if areBlanks(ctxt, buf.as_mut_ptr(), nbchar, 0 as std::ffi::c_int) != 0 {
                    if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                        ((*(*ctxt).sax).ignorableWhitespace).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf.as_mut_ptr(),
                            nbchar,
                        );
                    }
                } else {
                    if ((*(*ctxt).sax).characters).is_some() {
                        ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf.as_mut_ptr(),
                            nbchar,
                        );
                    }
                    if (*(*ctxt).sax).characters != (*(*ctxt).sax).ignorableWhitespace
                        && *(*ctxt).space == -(1 as std::ffi::c_int)
                    {
                        *(*ctxt).space = -(2 as std::ffi::c_int);
                    }
                }
            }
            nbchar = 0 as std::ffi::c_int;
            if (*ctxt).instate as std::ffi::c_int != XML_PARSER_CONTENT as std::ffi::c_int {
                return;
            }
        }
        count += 1;
        count;
        if count > 50 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            count = 0 as std::ffi::c_int;
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return;
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        cur = xmlCurrentChar(ctxt, &mut l);
    }
    if nbchar != 0 as std::ffi::c_int {
        buf[nbchar as usize] = 0 as xmlChar;
        if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
            if areBlanks(ctxt, buf.as_mut_ptr(), nbchar, 0 as std::ffi::c_int) != 0 {
                if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                    ((*(*ctxt).sax).ignorableWhitespace).expect("non-null function pointer")(
                        (*ctxt).userData,
                        buf.as_mut_ptr(),
                        nbchar,
                    );
                }
            } else {
                if ((*(*ctxt).sax).characters).is_some() {
                    ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                        (*ctxt).userData,
                        buf.as_mut_ptr(),
                        nbchar,
                    );
                }
                if (*(*ctxt).sax).characters != (*(*ctxt).sax).ignorableWhitespace
                    && *(*ctxt).space == -(1 as std::ffi::c_int)
                {
                    *(*ctxt).space = -(2 as std::ffi::c_int);
                }
            }
        }
    }
    if cur != 0 as std::ffi::c_int
        && (if cur < 0x100 as std::ffi::c_int {
            (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                || cur == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
        } else {
            (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                as std::ffi::c_int
        }) == 0
    {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"PCDATA invalid Char value %d\n\0" as *const u8 as *const std::ffi::c_char,
            cur,
        );
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
    }
}
#[no_mangle]
#[c2rust::src_loc = "4616:1"]
pub unsafe extern "C" fn xmlParseExternalID(
    mut ctxt: xmlParserCtxtPtr,
    mut publicID: *mut *mut xmlChar,
    mut strict: std::ffi::c_int,
) -> *mut xmlChar {
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    *publicID = 0 as *mut xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'S' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'Y' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'S' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'M' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'SYSTEM'\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        URI = xmlParseSystemLiteral(ctxt);
        if URI.is_null() {
            xmlFatalErr(ctxt, XML_ERR_URI_REQUIRED, 0 as *const std::ffi::c_char);
        }
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'P' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'U' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'B' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'L' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'PUBLIC'\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        *publicID = xmlParsePubidLiteral(ctxt);
        if (*publicID).is_null() {
            xmlFatalErr(ctxt, XML_ERR_PUBID_REQUIRED, 0 as *const std::ffi::c_char);
        }
        if strict != 0 {
            if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_SPACE_REQUIRED,
                    b"Space required after the Public Identifier\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
        } else {
            if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                return 0 as *mut xmlChar;
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32
            {
                return 0 as *mut xmlChar;
            }
        }
        URI = xmlParseSystemLiteral(ctxt);
        if URI.is_null() {
            xmlFatalErr(ctxt, XML_ERR_URI_REQUIRED, 0 as *const std::ffi::c_char);
        }
    }
    return URI;
}
#[c2rust::src_loc = "4683:1"]
unsafe extern "C" fn xmlParseCommentComplex(
    mut ctxt: xmlParserCtxtPtr,
    mut buf: *mut xmlChar,
    mut len: size_t,
    mut size: size_t,
) {
    let mut q: std::ffi::c_int = 0;
    let mut ql: std::ffi::c_int = 0;
    let mut r: std::ffi::c_int = 0;
    let mut rl: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut count: size_t = 0 as size_t;
    let mut inputid: std::ffi::c_int = 0;
    inputid = (*(*ctxt).input).id;
    if buf.is_null() {
        len = 0 as size_t;
        size = 100 as size_t;
        buf = xmlMallocAtomic.expect("non-null function pointer")(
            size.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
        ) as *mut xmlChar;
        if buf.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return;
        }
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    q = xmlCurrentChar(ctxt, &mut ql);
    if !(q == 0 as std::ffi::c_int) {
        if if q < 0x100 as std::ffi::c_int {
            (0x9 as std::ffi::c_int <= q && q <= 0xa as std::ffi::c_int
                || q == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= q) as std::ffi::c_int
        } else {
            (0x100 as std::ffi::c_int <= q && q <= 0xd7ff as std::ffi::c_int
                || 0xe000 as std::ffi::c_int <= q && q <= 0xfffd as std::ffi::c_int
                || 0x10000 as std::ffi::c_int <= q && q <= 0x10ffff as std::ffi::c_int)
                as std::ffi::c_int
        } == 0
        {
            xmlFatalErrMsgInt(
                ctxt,
                XML_ERR_INVALID_CHAR,
                b"xmlParseComment: invalid xmlChar value %d\n\0" as *const u8
                    as *const std::ffi::c_char,
                q,
            );
            xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
            return;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(ql as isize);
        r = xmlCurrentChar(ctxt, &mut rl);
        if !(r == 0 as std::ffi::c_int) {
            if if r < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= r && r <= 0xa as std::ffi::c_int
                    || r == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= r) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= r && r <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= r && r <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= r && r <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            } == 0
            {
                xmlFatalErrMsgInt(
                    ctxt,
                    XML_ERR_INVALID_CHAR,
                    b"xmlParseComment: invalid xmlChar value %d\n\0" as *const u8
                        as *const std::ffi::c_char,
                    q,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return;
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(rl as isize);
            cur = xmlCurrentChar(ctxt, &mut l);
            if !(cur == 0 as std::ffi::c_int) {
                while (if cur < 0x100 as std::ffi::c_int {
                    (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                        || cur == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
                } else {
                    (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                        || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                        || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                        as std::ffi::c_int
                }) != 0
                    && (cur != '>' as i32 || r != '-' as i32 || q != '-' as i32)
                {
                    if r == '-' as i32 && q == '-' as i32 {
                        xmlFatalErr(
                            ctxt,
                            XML_ERR_HYPHEN_IN_COMMENT,
                            0 as *const std::ffi::c_char,
                        );
                    }
                    if len > 10000000 as size_t
                        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        xmlFatalErrMsgStr(
                            ctxt,
                            XML_ERR_COMMENT_NOT_FINISHED,
                            b"Comment too big found\0" as *const u8 as *const std::ffi::c_char,
                            0 as *const xmlChar,
                        );
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        return;
                    }
                    if len.wrapping_add(5 as size_t) >= size {
                        let mut new_buf: *mut xmlChar = 0 as *mut xmlChar;
                        let mut new_size: size_t = 0;
                        new_size = size.wrapping_mul(2 as size_t);
                        new_buf = xmlRealloc.expect("non-null function pointer")(
                            buf as *mut std::ffi::c_void,
                            new_size,
                        ) as *mut xmlChar;
                        if new_buf.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                buf as *mut std::ffi::c_void,
                            );
                            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                            return;
                        }
                        buf = new_buf;
                        size = new_size;
                    }
                    if ql == 1 as std::ffi::c_int {
                        let fresh88 = len;
                        len = len.wrapping_add(1);
                        *buf.offset(fresh88 as isize) = q as xmlChar;
                    } else {
                        len = len
                            .wrapping_add(
                                xmlCopyCharMultiByte(&mut *buf.offset(len as isize), q) as size_t
                            );
                    }
                    q = r;
                    ql = rl;
                    r = cur;
                    rl = l;
                    count = count.wrapping_add(1);
                    count;
                    if count > 50 as size_t {
                        if (*ctxt).progressive == 0 as std::ffi::c_int
                            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                as std::ffi::c_long)
                                < 250 as std::ffi::c_long
                        {
                            xmlGROW(ctxt);
                        }
                        count = 0 as size_t;
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            xmlFree.expect("non-null function pointer")(
                                buf as *mut std::ffi::c_void,
                            );
                            return;
                        }
                    }
                    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                        (*(*ctxt).input).line += 1;
                        (*(*ctxt).input).line;
                        (*(*ctxt).input).col = 1 as std::ffi::c_int;
                    } else {
                        (*(*ctxt).input).col += 1;
                        (*(*ctxt).input).col;
                    }
                    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                    cur = xmlCurrentChar(ctxt, &mut l);
                    if cur == 0 as std::ffi::c_int {
                        if (*ctxt).progressive == 0 as std::ffi::c_int
                            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                                as std::ffi::c_long
                                > (2 as std::ffi::c_int * 250 as std::ffi::c_int)
                                    as std::ffi::c_long
                            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                as std::ffi::c_long)
                                < (2 as std::ffi::c_int * 250 as std::ffi::c_int)
                                    as std::ffi::c_long
                        {
                            xmlSHRINK(ctxt);
                        }
                        if (*ctxt).progressive == 0 as std::ffi::c_int
                            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                as std::ffi::c_long)
                                < 250 as std::ffi::c_long
                        {
                            xmlGROW(ctxt);
                        }
                        cur = xmlCurrentChar(ctxt, &mut l);
                    }
                }
                *buf.offset(len as isize) = 0 as xmlChar;
                if cur == 0 as std::ffi::c_int {
                    xmlFatalErrMsgStr(
                        ctxt,
                        XML_ERR_COMMENT_NOT_FINISHED,
                        b"Comment not terminated \n<!--%.50s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        buf,
                    );
                } else if if cur < 0x100 as std::ffi::c_int {
                    (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                        || cur == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
                } else {
                    (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                        || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                        || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                        as std::ffi::c_int
                } == 0
                {
                    xmlFatalErrMsgInt(
                        ctxt,
                        XML_ERR_INVALID_CHAR,
                        b"xmlParseComment: invalid xmlChar value %d\n\0" as *const u8
                            as *const std::ffi::c_char,
                        cur,
                    );
                } else {
                    if inputid != (*(*ctxt).input).id {
                        xmlFatalErrMsg(
                            ctxt,
                            XML_ERR_ENTITY_BOUNDARY,
                            b"Comment doesn't start and stop in the same entity\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                    }
                    xmlNextChar(ctxt);
                    if !((*ctxt).sax).is_null()
                        && ((*(*ctxt).sax).comment).is_some()
                        && (*ctxt).disableSAX == 0
                    {
                        ((*(*ctxt).sax).comment).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf,
                        );
                    }
                }
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return;
            }
        }
    }
    xmlFatalErrMsgStr(
        ctxt,
        XML_ERR_COMMENT_NOT_FINISHED,
        b"Comment not terminated\n\0" as *const u8 as *const std::ffi::c_char,
        0 as *const xmlChar,
    );
    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "4817:1"]
pub unsafe extern "C" fn xmlParseComment(mut ctxt: xmlParserCtxtPtr) {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut size: size_t = 100 as size_t;
    let mut len: size_t = 0 as size_t;
    let mut state: xmlParserInputState = XML_PARSER_START;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut nbchar: size_t = 0 as size_t;
    let mut ccol: std::ffi::c_int = 0;
    let mut inputid: std::ffi::c_int = 0;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
        || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != '!' as i32
        || *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
            != '-' as i32
        || *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
            != '-' as i32
    {
        return;
    }
    state = (*ctxt).instate;
    (*ctxt).instate = XML_PARSER_COMMENT;
    inputid = (*(*ctxt).input).id;
    (*ctxt).nbChars += 4 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 4 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    in_0 = (*(*ctxt).input).cur;
    loop {
        if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
            loop {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
                in_0 = in_0.offset(1);
                in_0;
                if !(*in_0 as std::ffi::c_int == 0xa as std::ffi::c_int) {
                    break;
                }
            }
        }
        loop {
            ccol = (*(*ctxt).input).col;
            while *in_0 as std::ffi::c_int > '-' as i32
                && *in_0 as std::ffi::c_int <= 0x7f as std::ffi::c_int
                || *in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
                    && (*in_0 as std::ffi::c_int) < '-' as i32
                || *in_0 as std::ffi::c_int == 0x9 as std::ffi::c_int
            {
                in_0 = in_0.offset(1);
                in_0;
                ccol += 1;
                ccol;
            }
            (*(*ctxt).input).col = ccol;
            if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                loop {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                    in_0 = in_0.offset(1);
                    in_0;
                    if !(*in_0 as std::ffi::c_int == 0xa as std::ffi::c_int) {
                        break;
                    }
                }
            } else {
                nbchar = in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long as size_t;
                if nbchar > 0 as size_t {
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).comment).is_some() {
                        if buf.is_null() {
                            if *in_0 as std::ffi::c_int == '-' as i32
                                && *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                    == '-' as i32
                            {
                                size = nbchar.wrapping_add(1 as size_t);
                            } else {
                                size = (100 as size_t).wrapping_add(nbchar);
                            }
                            buf = xmlMallocAtomic.expect("non-null function pointer")(
                                size.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                            ) as *mut xmlChar;
                            if buf.is_null() {
                                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                                (*ctxt).instate = state;
                                return;
                            }
                            len = 0 as size_t;
                        } else if len.wrapping_add(nbchar).wrapping_add(1 as size_t) >= size {
                            let mut new_buf: *mut xmlChar = 0 as *mut xmlChar;
                            size = size
                                .wrapping_add(len.wrapping_add(nbchar).wrapping_add(100 as size_t));
                            new_buf = xmlRealloc.expect("non-null function pointer")(
                                buf as *mut std::ffi::c_void,
                                size.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                            ) as *mut xmlChar;
                            if new_buf.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    buf as *mut std::ffi::c_void,
                                );
                                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                                (*ctxt).instate = state;
                                return;
                            }
                            buf = new_buf;
                        }
                        memcpy(
                            &mut *buf.offset(len as isize) as *mut xmlChar as *mut std::ffi::c_void,
                            (*(*ctxt).input).cur as *const std::ffi::c_void,
                            nbchar,
                        );
                        len = len.wrapping_add(nbchar);
                        *buf.offset(len as isize) = 0 as xmlChar;
                    }
                }
                if len > 10000000 as size_t
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErrMsgStr(
                        ctxt,
                        XML_ERR_COMMENT_NOT_FINISHED,
                        b"Comment too big found\0" as *const u8 as *const std::ffi::c_char,
                        0 as *const xmlChar,
                    );
                    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                    return;
                }
                (*(*ctxt).input).cur = in_0;
                if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                    in_0 = in_0.offset(1);
                    in_0;
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                }
                if *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int {
                    in_0 = in_0.offset(1);
                    in_0;
                    if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                        (*(*ctxt).input).cur = in_0;
                        in_0 = in_0.offset(1);
                        in_0;
                        (*(*ctxt).input).line += 1;
                        (*(*ctxt).input).line;
                        (*(*ctxt).input).col = 1 as std::ffi::c_int;
                        break;
                    } else {
                        in_0 = in_0.offset(-1);
                        in_0;
                    }
                }
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                {
                    xmlSHRINK(ctxt);
                }
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                    return;
                }
                in_0 = (*(*ctxt).input).cur;
                if !(*in_0 as std::ffi::c_int == '-' as i32) {
                    break;
                }
                if *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32 {
                    if *in_0.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '>' as i32
                    {
                        if (*(*ctxt).input).id != inputid {
                            xmlFatalErrMsg(
                                ctxt,
                                XML_ERR_ENTITY_BOUNDARY,
                                b"comment doesn't start and stop in the same entity\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                            );
                        }
                        (*ctxt).nbChars += 3 as std::ffi::c_long;
                        (*(*ctxt).input).cur =
                            ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                        (*(*ctxt).input).col += 3 as std::ffi::c_int;
                        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                        }
                        if !((*ctxt).sax).is_null()
                            && ((*(*ctxt).sax).comment).is_some()
                            && (*ctxt).disableSAX == 0
                        {
                            if !buf.is_null() {
                                ((*(*ctxt).sax).comment).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    buf,
                                );
                            } else {
                                ((*(*ctxt).sax).comment).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                );
                            }
                        }
                        if !buf.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                buf as *mut std::ffi::c_void,
                            );
                        }
                        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
                            (*ctxt).instate = state;
                        }
                        return;
                    }
                    if !buf.is_null() {
                        xmlFatalErrMsgStr(
                            ctxt,
                            XML_ERR_HYPHEN_IN_COMMENT,
                            b"Double hyphen within comment: <!--%.50s\n\0" as *const u8
                                as *const std::ffi::c_char,
                            buf,
                        );
                    } else {
                        xmlFatalErrMsgStr(
                            ctxt,
                            XML_ERR_HYPHEN_IN_COMMENT,
                            b"Double hyphen within comment\n\0" as *const u8
                                as *const std::ffi::c_char,
                            0 as *const xmlChar,
                        );
                    }
                    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        return;
                    }
                    in_0 = in_0.offset(1);
                    in_0;
                    (*(*ctxt).input).col += 1;
                    (*(*ctxt).input).col;
                }
                in_0 = in_0.offset(1);
                in_0;
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
        }
        if !(*in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7f as std::ffi::c_int
            || *in_0 as std::ffi::c_int == 0x9 as std::ffi::c_int)
        {
            break;
        }
    }
    xmlParseCommentComplex(ctxt, buf, len, size);
    (*ctxt).instate = state;
}
#[no_mangle]
#[c2rust::src_loc = "4993:1"]
pub unsafe extern "C" fn xmlParsePITarget(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    name = xmlParseName(ctxt);
    if !name.is_null()
        && (*name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
            || *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'X' as i32)
        && (*name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
            || *name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'M' as i32)
        && (*name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
            || *name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'L' as i32)
    {
        let mut i: std::ffi::c_int = 0;
        if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
            && *name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
            && *name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
            && *name.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
        {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_RESERVED_XML_NAME,
                b"XML declaration allowed only at the start of the document\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return name;
        } else if *name.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int
        {
            xmlFatalErr(
                ctxt,
                XML_ERR_RESERVED_XML_NAME,
                0 as *const std::ffi::c_char,
            );
            return name;
        }
        i = 0 as std::ffi::c_int;
        while !(xmlW3CPIs[i as usize]).is_null() {
            if xmlStrEqual(name, xmlW3CPIs[i as usize] as *const xmlChar) != 0 {
                return name;
            }
            i += 1;
            i;
        }
        xmlWarningMsg(
            ctxt,
            XML_ERR_RESERVED_XML_NAME,
            b"xmlParsePITarget: invalid name prefix 'xml'\n\0" as *const u8
                as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    if !name.is_null() && !(xmlStrchr(name, ':' as i32 as xmlChar)).is_null() {
        xmlNsErr(
            ctxt,
            XML_NS_ERR_COLON,
            b"colons are forbidden from PI names '%s'\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    return name;
}
#[c2rust::src_loc = "5044:1"]
unsafe extern "C" fn xmlParseCatalogPI(mut ctxt: xmlParserCtxtPtr, mut catalog: *const xmlChar) {
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut tmp: *const xmlChar = 0 as *const xmlChar;
    let mut base: *const xmlChar = 0 as *const xmlChar;
    let mut marker: xmlChar = 0;
    tmp = catalog;
    while *tmp as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *tmp as std::ffi::c_int
            && *tmp as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *tmp as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        tmp = tmp.offset(1);
        tmp;
    }
    if !(xmlStrncmp(
        tmp,
        b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        7 as std::ffi::c_int,
    ) != 0)
    {
        tmp = tmp.offset(7 as std::ffi::c_int as isize);
        while *tmp as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *tmp as std::ffi::c_int
                && *tmp as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *tmp as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            tmp = tmp.offset(1);
            tmp;
        }
        if *tmp as std::ffi::c_int != '=' as i32 {
            return;
        }
        tmp = tmp.offset(1);
        tmp;
        while *tmp as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *tmp as std::ffi::c_int
                && *tmp as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *tmp as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            tmp = tmp.offset(1);
            tmp;
        }
        marker = *tmp;
        if !(marker as std::ffi::c_int != '\'' as i32 && marker as std::ffi::c_int != '"' as i32) {
            tmp = tmp.offset(1);
            tmp;
            base = tmp;
            while *tmp as std::ffi::c_int != 0 as std::ffi::c_int
                && *tmp as std::ffi::c_int != marker as std::ffi::c_int
            {
                tmp = tmp.offset(1);
                tmp;
            }
            if !(*tmp as std::ffi::c_int == 0 as std::ffi::c_int) {
                URL = xmlStrndup(
                    base,
                    tmp.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
                tmp = tmp.offset(1);
                tmp;
                while *tmp as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *tmp as std::ffi::c_int
                        && *tmp as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *tmp as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    tmp = tmp.offset(1);
                    tmp;
                }
                if !(*tmp as std::ffi::c_int != 0 as std::ffi::c_int) {
                    if !URL.is_null() {
                        (*ctxt).catalogs = xmlCatalogAddLocal((*ctxt).catalogs, URL);
                        xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                    }
                    return;
                }
            }
        }
    }
    xmlWarningMsg(
        ctxt,
        XML_WAR_CATALOG_PI,
        b"Catalog PI syntax error: %s\n\0" as *const u8 as *const std::ffi::c_char,
        catalog,
        0 as *const xmlChar,
    );
    if !URL.is_null() {
        xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "5101:1"]
pub unsafe extern "C" fn xmlParsePI(mut ctxt: xmlParserCtxtPtr) {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: size_t = 0 as size_t;
    let mut size: size_t = 100 as size_t;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut target: *const xmlChar = 0 as *const xmlChar;
    let mut state: xmlParserInputState = XML_PARSER_START;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '?' as i32
    {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        state = (*ctxt).instate;
        (*ctxt).instate = XML_PARSER_PI;
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
        target = xmlParsePITarget(ctxt);
        if !target.is_null() {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '>' as i32
            {
                if inputid != (*(*ctxt).input).id {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ENTITY_BOUNDARY,
                        b"PI declaration doesn't start and stop in the same entity\n\0" as *const u8
                            as *const std::ffi::c_char,
                    );
                }
                (*ctxt).nbChars += 2 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 2 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
                if !((*ctxt).sax).is_null()
                    && (*ctxt).disableSAX == 0
                    && ((*(*ctxt).sax).processingInstruction).is_some()
                {
                    ((*(*ctxt).sax).processingInstruction).expect("non-null function pointer")(
                        (*ctxt).userData,
                        target,
                        0 as *const xmlChar,
                    );
                }
                if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
                    (*ctxt).instate = state;
                }
                return;
            }
            buf = xmlMallocAtomic.expect("non-null function pointer")(
                size.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buf.is_null() {
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                (*ctxt).instate = state;
                return;
            }
            if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_SPACE_REQUIRED,
                    b"ParsePI: PI %s space expected\n\0" as *const u8 as *const std::ffi::c_char,
                    target,
                );
            }
            cur = xmlCurrentChar(ctxt, &mut l);
            while (if cur < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                    || cur == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            }) != 0
                && (cur != '?' as i32
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        != '>' as i32)
            {
                if len.wrapping_add(5 as size_t) >= size {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    let mut new_size: size_t = size.wrapping_mul(2 as size_t);
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buf as *mut std::ffi::c_void,
                        new_size,
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        (*ctxt).instate = state;
                        return;
                    }
                    buf = tmp;
                    size = new_size;
                }
                count += 1;
                count;
                if count > 50 as std::ffi::c_int {
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlGROW(ctxt);
                    }
                    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        return;
                    }
                    count = 0 as std::ffi::c_int;
                    if len > 10000000 as size_t
                        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        xmlFatalErrMsgStr(
                            ctxt,
                            XML_ERR_PI_NOT_FINISHED,
                            b"PI %s too big found\0" as *const u8 as *const std::ffi::c_char,
                            target,
                        );
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        (*ctxt).instate = state;
                        return;
                    }
                }
                if l == 1 as std::ffi::c_int {
                    let fresh89 = len;
                    len = len.wrapping_add(1);
                    *buf.offset(fresh89 as isize) = cur as xmlChar;
                } else {
                    len = len.wrapping_add(
                        xmlCopyCharMultiByte(&mut *buf.offset(len as isize), cur) as size_t,
                    );
                }
                if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                } else {
                    (*(*ctxt).input).col += 1;
                    (*(*ctxt).input).col;
                }
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                cur = xmlCurrentChar(ctxt, &mut l);
                if cur == 0 as std::ffi::c_int {
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long
                            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                    {
                        xmlSHRINK(ctxt);
                    }
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlGROW(ctxt);
                    }
                    cur = xmlCurrentChar(ctxt, &mut l);
                }
            }
            if len > 10000000 as size_t
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_PI_NOT_FINISHED,
                    b"PI %s too big found\0" as *const u8 as *const std::ffi::c_char,
                    target,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                (*ctxt).instate = state;
                return;
            }
            *buf.offset(len as isize) = 0 as xmlChar;
            if cur != '?' as i32 {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_PI_NOT_FINISHED,
                    b"ParsePI: PI %s never end ...\n\0" as *const u8 as *const std::ffi::c_char,
                    target,
                );
            } else {
                if inputid != (*(*ctxt).input).id {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ENTITY_BOUNDARY,
                        b"PI declaration doesn't start and stop in the same entity\n\0" as *const u8
                            as *const std::ffi::c_char,
                    );
                }
                (*ctxt).nbChars += 2 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 2 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
                if (state as std::ffi::c_int == XML_PARSER_MISC as std::ffi::c_int
                    || state as std::ffi::c_int == XML_PARSER_START as std::ffi::c_int)
                    && xmlStrEqual(
                        target,
                        b"oasis-xml-catalog\0" as *const u8 as *const std::ffi::c_char
                            as *const xmlChar,
                    ) != 0
                {
                    let mut allow: xmlCatalogAllow = xmlCatalogGetDefaults();
                    if allow as std::ffi::c_uint
                        == XML_CATA_ALLOW_DOCUMENT as std::ffi::c_int as std::ffi::c_uint
                        || allow as std::ffi::c_uint
                            == XML_CATA_ALLOW_ALL as std::ffi::c_int as std::ffi::c_uint
                    {
                        xmlParseCatalogPI(ctxt, buf);
                    }
                }
                if !((*ctxt).sax).is_null()
                    && (*ctxt).disableSAX == 0
                    && ((*(*ctxt).sax).processingInstruction).is_some()
                {
                    ((*(*ctxt).sax).processingInstruction).expect("non-null function pointer")(
                        (*ctxt).userData,
                        target,
                        buf,
                    );
                }
            }
            xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
        } else {
            xmlFatalErr(ctxt, XML_ERR_PI_NOT_STARTED, 0 as *const std::ffi::c_char);
        }
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
            (*ctxt).instate = state;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "5263:1"]
pub unsafe extern "C" fn xmlParseNotationDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut Pubid: *mut xmlChar = 0 as *mut xmlChar;
    let mut Systemid: *mut xmlChar = 0 as *mut xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(9 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
    {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
        (*ctxt).nbChars += 10 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(10 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 10 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after '<!NOTATION'\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        name = xmlParseName(ctxt);
        if name.is_null() {
            xmlFatalErr(
                ctxt,
                XML_ERR_NOTATION_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
            return;
        }
        if !(xmlStrchr(name, ':' as i32 as xmlChar)).is_null() {
            xmlNsErr(
                ctxt,
                XML_NS_ERR_COLON,
                b"colons are forbidden from notation names '%s'\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after the NOTATION name'\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return;
        }
        Systemid = xmlParseExternalID(ctxt, &mut Pubid, 0 as std::ffi::c_int);
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
            if inputid != (*(*ctxt).input).id {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"Notation declaration doesn't start and stop in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
            if !((*ctxt).sax).is_null()
                && (*ctxt).disableSAX == 0
                && ((*(*ctxt).sax).notationDecl).is_some()
            {
                ((*(*ctxt).sax).notationDecl).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                    Pubid,
                    Systemid,
                );
            }
        } else {
            xmlFatalErr(
                ctxt,
                XML_ERR_NOTATION_NOT_FINISHED,
                0 as *const std::ffi::c_char,
            );
        }
        if !Systemid.is_null() {
            xmlFree.expect("non-null function pointer")(Systemid as *mut std::ffi::c_void);
        }
        if !Pubid.is_null() {
            xmlFree.expect("non-null function pointer")(Pubid as *mut std::ffi::c_void);
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "5341:1"]
pub unsafe extern "C" fn xmlParseEntityDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut value: *mut xmlChar = 0 as *mut xmlChar;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    let mut literal: *mut xmlChar = 0 as *mut xmlChar;
    let mut ndata: *const xmlChar = 0 as *const xmlChar;
    let mut isParameter: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut orig: *mut xmlChar = 0 as *mut xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'Y' as i32
    {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after '<!ENTITY'\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '%' as i32 {
            xmlNextChar(ctxt);
            if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_SPACE_REQUIRED,
                    b"Space required after '%%'\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            isParameter = 1 as std::ffi::c_int;
        }
        name = xmlParseName(ctxt);
        if name.is_null() {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_NAME_REQUIRED,
                b"xmlParseEntityDecl: no name\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        if !(xmlStrchr(name, ':' as i32 as xmlChar)).is_null() {
            xmlNsErr(
                ctxt,
                XML_NS_ERR_COLON,
                b"colons are forbidden from entities names '%s'\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after the entity name\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        (*ctxt).instate = XML_PARSER_ENTITY_DECL;
        if isParameter != 0 {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32
                || *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32
            {
                value = xmlParseEntityValue(ctxt, &mut orig);
                if !value.is_null() {
                    if !((*ctxt).sax).is_null()
                        && (*ctxt).disableSAX == 0
                        && ((*(*ctxt).sax).entityDecl).is_some()
                    {
                        ((*(*ctxt).sax).entityDecl).expect("non-null function pointer")(
                            (*ctxt).userData,
                            name,
                            XML_INTERNAL_PARAMETER_ENTITY as std::ffi::c_int,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            value,
                        );
                    }
                }
            } else {
                URI = xmlParseExternalID(ctxt, &mut literal, 1 as std::ffi::c_int);
                if URI.is_null() && literal.is_null() {
                    xmlFatalErr(ctxt, XML_ERR_VALUE_REQUIRED, 0 as *const std::ffi::c_char);
                }
                if !URI.is_null() {
                    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
                    uri = xmlParseURI(URI as *const std::ffi::c_char);
                    if uri.is_null() {
                        xmlErrMsgStr(
                            ctxt,
                            XML_ERR_INVALID_URI,
                            b"Invalid URI: %s\n\0" as *const u8 as *const std::ffi::c_char,
                            URI,
                        );
                    } else {
                        if !((*uri).fragment).is_null() {
                            xmlFatalErr(ctxt, XML_ERR_URI_FRAGMENT, 0 as *const std::ffi::c_char);
                        } else if !((*ctxt).sax).is_null()
                            && (*ctxt).disableSAX == 0
                            && ((*(*ctxt).sax).entityDecl).is_some()
                        {
                            ((*(*ctxt).sax).entityDecl).expect("non-null function pointer")(
                                (*ctxt).userData,
                                name,
                                XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int,
                                literal,
                                URI,
                                0 as *mut xmlChar,
                            );
                        }
                        xmlFreeURI(uri);
                    }
                }
            }
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32
        {
            value = xmlParseEntityValue(ctxt, &mut orig);
            if !((*ctxt).sax).is_null()
                && (*ctxt).disableSAX == 0
                && ((*(*ctxt).sax).entityDecl).is_some()
            {
                ((*(*ctxt).sax).entityDecl).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                    XML_INTERNAL_GENERAL_ENTITY as std::ffi::c_int,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                    value,
                );
            }
            if ((*ctxt).myDoc).is_null()
                || xmlStrEqual(
                    (*(*ctxt).myDoc).version,
                    b"SAX compatibility mode document\0" as *const u8 as *const std::ffi::c_char
                        as *mut xmlChar,
                ) != 0
            {
                if ((*ctxt).myDoc).is_null() {
                    (*ctxt).myDoc = xmlNewDoc(
                        b"SAX compatibility mode document\0" as *const u8 as *const std::ffi::c_char
                            as *mut xmlChar,
                    );
                    if ((*ctxt).myDoc).is_null() {
                        xmlErrMemory(
                            ctxt,
                            b"New Doc failed\0" as *const u8 as *const std::ffi::c_char,
                        );
                        return;
                    }
                    (*(*ctxt).myDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
                }
                if ((*(*ctxt).myDoc).intSubset).is_null() {
                    (*(*ctxt).myDoc).intSubset = xmlNewDtd(
                        (*ctxt).myDoc,
                        b"fake\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    ) as *mut _xmlDtd;
                }
                xmlSAX2EntityDecl(
                    ctxt as *mut std::ffi::c_void,
                    name,
                    XML_INTERNAL_GENERAL_ENTITY as std::ffi::c_int,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                    value,
                );
            }
        } else {
            URI = xmlParseExternalID(ctxt, &mut literal, 1 as std::ffi::c_int);
            if URI.is_null() && literal.is_null() {
                xmlFatalErr(ctxt, XML_ERR_VALUE_REQUIRED, 0 as *const std::ffi::c_char);
            }
            if !URI.is_null() {
                let mut uri_0: xmlURIPtr = 0 as *mut xmlURI;
                uri_0 = xmlParseURI(URI as *const std::ffi::c_char);
                if uri_0.is_null() {
                    xmlErrMsgStr(
                        ctxt,
                        XML_ERR_INVALID_URI,
                        b"Invalid URI: %s\n\0" as *const u8 as *const std::ffi::c_char,
                        URI,
                    );
                } else {
                    if !((*uri_0).fragment).is_null() {
                        xmlFatalErr(ctxt, XML_ERR_URI_FRAGMENT, 0 as *const std::ffi::c_char);
                    }
                    xmlFreeURI(uri_0);
                }
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
                && xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int
            {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_SPACE_REQUIRED,
                    b"Space required before 'NDATA'\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'N' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'D' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'A' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'T' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'A' as i32
            {
                (*ctxt).nbChars += 5 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 5 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
                if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_SPACE_REQUIRED,
                        b"Space required after 'NDATA'\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                ndata = xmlParseName(ctxt);
                if !((*ctxt).sax).is_null()
                    && (*ctxt).disableSAX == 0
                    && ((*(*ctxt).sax).unparsedEntityDecl).is_some()
                {
                    ((*(*ctxt).sax).unparsedEntityDecl).expect("non-null function pointer")(
                        (*ctxt).userData,
                        name,
                        literal,
                        URI,
                        ndata,
                    );
                }
            } else {
                if !((*ctxt).sax).is_null()
                    && (*ctxt).disableSAX == 0
                    && ((*(*ctxt).sax).entityDecl).is_some()
                {
                    ((*(*ctxt).sax).entityDecl).expect("non-null function pointer")(
                        (*ctxt).userData,
                        name,
                        XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int,
                        literal,
                        URI,
                        0 as *mut xmlChar,
                    );
                }
                if (*ctxt).replaceEntities != 0 as std::ffi::c_int
                    && (((*ctxt).myDoc).is_null()
                        || xmlStrEqual(
                            (*(*ctxt).myDoc).version,
                            b"SAX compatibility mode document\0" as *const u8
                                as *const std::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                {
                    if ((*ctxt).myDoc).is_null() {
                        (*ctxt).myDoc = xmlNewDoc(
                            b"SAX compatibility mode document\0" as *const u8
                                as *const std::ffi::c_char
                                as *mut xmlChar,
                        );
                        if ((*ctxt).myDoc).is_null() {
                            xmlErrMemory(
                                ctxt,
                                b"New Doc failed\0" as *const u8 as *const std::ffi::c_char,
                            );
                            return;
                        }
                        (*(*ctxt).myDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
                    }
                    if ((*(*ctxt).myDoc).intSubset).is_null() {
                        (*(*ctxt).myDoc).intSubset = xmlNewDtd(
                            (*ctxt).myDoc,
                            b"fake\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                        ) as *mut _xmlDtd;
                    }
                    xmlSAX2EntityDecl(
                        ctxt as *mut std::ffi::c_void,
                        name,
                        XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int,
                        literal,
                        URI,
                        0 as *mut xmlChar,
                    );
                }
            }
        }
        if !((*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int) {
            xmlSkipBlankChars(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_ENTITY_NOT_FINISHED,
                    b"xmlParseEntityDecl: entity %s not terminated\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                );
                xmlHaltParser(ctxt);
            } else {
                if inputid != (*(*ctxt).input).id {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ENTITY_BOUNDARY,
                        b"Entity declaration doesn't start and stop in the same entity\n\0"
                            as *const u8 as *const std::ffi::c_char,
                    );
                }
                xmlNextChar(ctxt);
            }
            if !orig.is_null() {
                let mut cur: xmlEntityPtr = 0 as xmlEntityPtr;
                if isParameter != 0 {
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).getParameterEntity).is_some() {
                        cur = ((*(*ctxt).sax).getParameterEntity)
                            .expect("non-null function pointer")(
                            (*ctxt).userData, name
                        );
                    }
                } else {
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).getEntity).is_some() {
                        cur = ((*(*ctxt).sax).getEntity).expect("non-null function pointer")(
                            (*ctxt).userData,
                            name,
                        );
                    }
                    if cur.is_null() && (*ctxt).userData == ctxt as *mut std::ffi::c_void {
                        cur = xmlSAX2GetEntity(ctxt as *mut std::ffi::c_void, name);
                    }
                }
                if !cur.is_null() && ((*cur).orig).is_null() {
                    (*cur).orig = orig;
                    orig = 0 as *mut xmlChar;
                }
            }
        }
        if !value.is_null() {
            xmlFree.expect("non-null function pointer")(value as *mut std::ffi::c_void);
        }
        if !URI.is_null() {
            xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
        }
        if !literal.is_null() {
            xmlFree.expect("non-null function pointer")(literal as *mut std::ffi::c_void);
        }
        if !orig.is_null() {
            xmlFree.expect("non-null function pointer")(orig as *mut std::ffi::c_void);
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "5614:1"]
pub unsafe extern "C" fn xmlParseDefaultDecl(
    mut ctxt: xmlParserCtxtPtr,
    mut value: *mut *mut xmlChar,
) -> std::ffi::c_int {
    let mut val: std::ffi::c_int = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    *value = 0 as *mut xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '#' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'R' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'Q' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'U' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'R' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
    {
        (*ctxt).nbChars += 9 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 9 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_REQUIRED as std::ffi::c_int;
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '#' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'M' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'P' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'L' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
    {
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_IMPLIED as std::ffi::c_int;
    }
    val = XML_ATTRIBUTE_NONE as std::ffi::c_int;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '#' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'F' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'X' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        val = XML_ATTRIBUTE_FIXED as std::ffi::c_int;
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after '#FIXED'\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    ret = xmlParseAttValue(ctxt);
    (*ctxt).instate = XML_PARSER_DTD;
    if ret.is_null() {
        xmlFatalErrMsg(
            ctxt,
            (*ctxt).errNo as xmlParserErrors,
            b"Attribute default value declaration error\n\0" as *const u8
                as *const std::ffi::c_char,
        );
    } else {
        *value = ret;
    }
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "5664:1"]
pub unsafe extern "C" fn xmlParseNotationType(mut ctxt: xmlParserCtxtPtr) -> xmlEnumerationPtr {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ret: xmlEnumerationPtr = 0 as xmlEnumerationPtr;
    let mut last: xmlEnumerationPtr = 0 as xmlEnumerationPtr;
    let mut cur: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    let mut tmp: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '(' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOTATION_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as xmlEnumerationPtr;
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    loop {
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        name = xmlParseName(ctxt);
        if name.is_null() {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_NAME_REQUIRED,
                b"Name expected in NOTATION declaration\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            xmlFreeEnumeration(ret);
            return 0 as xmlEnumerationPtr;
        }
        tmp = ret;
        while !tmp.is_null() {
            if xmlStrEqual(name, (*tmp).name) != 0 {
                xmlValidityError(
                    ctxt,
                    XML_DTD_DUP_TOKEN,
                    b"standalone: attribute notation value token %s duplicated\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    0 as *const xmlChar,
                );
                if xmlDictOwns((*ctxt).dict, name) == 0 {
                    xmlFree.expect("non-null function pointer")(
                        name as *mut xmlChar as *mut std::ffi::c_void,
                    );
                }
                break;
            } else {
                tmp = (*tmp).next as xmlEnumerationPtr;
            }
        }
        if tmp.is_null() {
            cur = xmlCreateEnumeration(name);
            if cur.is_null() {
                xmlFreeEnumeration(ret);
                return 0 as xmlEnumerationPtr;
            }
            if last.is_null() {
                last = cur;
                ret = last;
            } else {
                (*last).next = cur as *mut _xmlEnumeration;
                last = cur;
            }
        }
        xmlSkipBlankChars(ctxt);
        if !(*(*(*ctxt).input).cur as std::ffi::c_int == '|' as i32) {
            break;
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != ')' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOTATION_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        xmlFreeEnumeration(ret);
        return 0 as xmlEnumerationPtr;
    }
    xmlNextChar(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5734:1"]
pub unsafe extern "C" fn xmlParseEnumerationType(mut ctxt: xmlParserCtxtPtr) -> xmlEnumerationPtr {
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: xmlEnumerationPtr = 0 as xmlEnumerationPtr;
    let mut last: xmlEnumerationPtr = 0 as xmlEnumerationPtr;
    let mut cur: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    let mut tmp: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '(' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ATTLIST_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as xmlEnumerationPtr;
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    loop {
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        name = xmlParseNmtoken(ctxt);
        if name.is_null() {
            xmlFatalErr(ctxt, XML_ERR_NMTOKEN_REQUIRED, 0 as *const std::ffi::c_char);
            return ret;
        }
        tmp = ret;
        while !tmp.is_null() {
            if xmlStrEqual(name, (*tmp).name) != 0 {
                xmlValidityError(
                    ctxt,
                    XML_DTD_DUP_TOKEN,
                    b"standalone: attribute enumeration value token %s duplicated\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    0 as *const xmlChar,
                );
                if xmlDictOwns((*ctxt).dict, name) == 0 {
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                }
                break;
            } else {
                tmp = (*tmp).next as xmlEnumerationPtr;
            }
        }
        if tmp.is_null() {
            cur = xmlCreateEnumeration(name);
            if xmlDictOwns((*ctxt).dict, name) == 0 {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            }
            if cur.is_null() {
                xmlFreeEnumeration(ret);
                return 0 as xmlEnumerationPtr;
            }
            if last.is_null() {
                last = cur;
                ret = last;
            } else {
                (*last).next = cur as *mut _xmlEnumeration;
                last = cur;
            }
        }
        xmlSkipBlankChars(ctxt);
        if !(*(*(*ctxt).input).cur as std::ffi::c_int == '|' as i32) {
            break;
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != ')' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ATTLIST_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        return ret;
    }
    xmlNextChar(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5803:1"]
pub unsafe extern "C" fn xmlParseEnumeratedType(
    mut ctxt: xmlParserCtxtPtr,
    mut tree: *mut xmlEnumerationPtr,
) -> std::ffi::c_int {
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
    {
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'NOTATION'\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
        *tree = xmlParseNotationType(ctxt);
        if (*tree).is_null() {
            return 0 as std::ffi::c_int;
        }
        return XML_ATTRIBUTE_NOTATION as std::ffi::c_int;
    }
    *tree = xmlParseEnumerationType(ctxt);
    if (*tree).is_null() {
        return 0 as std::ffi::c_int;
    }
    return XML_ATTRIBUTE_ENUMERATION as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5866:1"]
pub unsafe extern "C" fn xmlParseAttributeType(
    mut ctxt: xmlParserCtxtPtr,
    mut tree: *mut xmlEnumerationPtr,
) -> std::ffi::c_int {
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
    {
        (*ctxt).nbChars += 5 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 5 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_CDATA as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'R' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'F' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'S' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_IDREFS as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'R' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'F' as i32
    {
        (*ctxt).nbChars += 5 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 5 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_IDREF as std::ffi::c_int;
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == 'I' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == 'D' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_ID as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'Y' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_ENTITY as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'S' as i32
    {
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_ENTITIES as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'M' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'K' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'S' as i32
    {
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_NMTOKENS as std::ffi::c_int;
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'M' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'K' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
    {
        (*ctxt).nbChars += 7 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 7 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        return XML_ATTRIBUTE_NMTOKEN as std::ffi::c_int;
    }
    return xmlParseEnumeratedType(ctxt, tree);
}
#[no_mangle]
#[c2rust::src_loc = "5908:1"]
pub unsafe extern "C" fn xmlParseAttributeListDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut elemName: *const xmlChar = 0 as *const xmlChar;
    let mut attrName: *const xmlChar = 0 as *const xmlChar;
    let mut tree: xmlEnumerationPtr = 0 as *mut xmlEnumeration;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'L' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'S' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
    {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        (*ctxt).nbChars += 9 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 9 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after '<!ATTLIST'\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        elemName = xmlParseName(ctxt);
        if elemName.is_null() {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_NAME_REQUIRED,
                b"ATTLIST: no name for Element\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        while *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            let mut type_0: std::ffi::c_int = 0;
            let mut def: std::ffi::c_int = 0;
            let mut defaultValue: *mut xmlChar = 0 as *mut xmlChar;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            tree = 0 as xmlEnumerationPtr;
            attrName = xmlParseName(ctxt);
            if attrName.is_null() {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_NAME_REQUIRED,
                    b"ATTLIST: no name for Attribute\n\0" as *const u8 as *const std::ffi::c_char,
                );
                break;
            } else {
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_SPACE_REQUIRED,
                        b"Space required after the attribute name\n\0" as *const u8
                            as *const std::ffi::c_char,
                    );
                    break;
                } else {
                    type_0 = xmlParseAttributeType(ctxt, &mut tree);
                    if type_0 <= 0 as std::ffi::c_int {
                        break;
                    }
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlGROW(ctxt);
                    }
                    if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                        xmlFatalErrMsg(
                            ctxt,
                            XML_ERR_SPACE_REQUIRED,
                            b"Space required after the attribute type\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        if !tree.is_null() {
                            xmlFreeEnumeration(tree);
                        }
                        break;
                    } else {
                        def = xmlParseDefaultDecl(ctxt, &mut defaultValue);
                        if def <= 0 as std::ffi::c_int {
                            if !defaultValue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    defaultValue as *mut std::ffi::c_void,
                                );
                            }
                            if !tree.is_null() {
                                xmlFreeEnumeration(tree);
                            }
                            break;
                        } else {
                            if type_0 != XML_ATTRIBUTE_CDATA as std::ffi::c_int
                                && !defaultValue.is_null()
                            {
                                xmlAttrNormalizeSpace(defaultValue, defaultValue);
                            }
                            if (*ctxt).progressive == 0 as std::ffi::c_int
                                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                    as std::ffi::c_long)
                                    < 250 as std::ffi::c_long
                            {
                                xmlGROW(ctxt);
                            }
                            if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
                                if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
                                    xmlFatalErrMsg(
                                        ctxt,
                                        XML_ERR_SPACE_REQUIRED,
                                        b"Space required after the attribute default value\n\0"
                                            as *const u8
                                            as *const std::ffi::c_char,
                                    );
                                    if !defaultValue.is_null() {
                                        xmlFree.expect("non-null function pointer")(
                                            defaultValue as *mut std::ffi::c_void,
                                        );
                                    }
                                    if !tree.is_null() {
                                        xmlFreeEnumeration(tree);
                                    }
                                    break;
                                }
                            }
                            if !((*ctxt).sax).is_null()
                                && (*ctxt).disableSAX == 0
                                && ((*(*ctxt).sax).attributeDecl).is_some()
                            {
                                ((*(*ctxt).sax).attributeDecl).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    elemName,
                                    attrName,
                                    type_0,
                                    def,
                                    defaultValue,
                                    tree,
                                );
                            } else if !tree.is_null() {
                                xmlFreeEnumeration(tree);
                            }
                            if (*ctxt).sax2 != 0
                                && !defaultValue.is_null()
                                && def != XML_ATTRIBUTE_IMPLIED as std::ffi::c_int
                                && def != XML_ATTRIBUTE_REQUIRED as std::ffi::c_int
                            {
                                xmlAddDefAttrs(ctxt, elemName, attrName, defaultValue);
                            }
                            if (*ctxt).sax2 != 0 {
                                xmlAddSpecialAttr(ctxt, elemName, attrName, type_0);
                            }
                            if !defaultValue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    defaultValue as *mut std::ffi::c_void,
                                );
                            }
                            if (*ctxt).progressive == 0 as std::ffi::c_int
                                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                                    as std::ffi::c_long)
                                    < 250 as std::ffi::c_long
                            {
                                xmlGROW(ctxt);
                            }
                        }
                    }
                }
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
            if inputid != (*(*ctxt).input).id {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"Attribute list declaration doesn't start and stop in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "6036:1"]
pub unsafe extern "C" fn xmlParseElementMixedContentDecl(
    mut ctxt: xmlParserCtxtPtr,
    mut inputchk: std::ffi::c_int,
) -> xmlElementContentPtr {
    let mut ret: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut cur: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut n: xmlElementContentPtr = 0 as *mut xmlElementContent;
    let mut elem: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '#' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'P' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
    {
        (*ctxt).nbChars += 7 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 7 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ')' as i32 {
            if (*(*ctxt).input).id != inputchk {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"Element content declaration doesn't start and stop in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
            ret = xmlNewDocElementContent(
                (*ctxt).myDoc,
                0 as *const xmlChar,
                XML_ELEMENT_CONTENT_PCDATA,
            );
            if ret.is_null() {
                return 0 as xmlElementContentPtr;
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int == '*' as i32 {
                (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
                xmlNextChar(ctxt);
            }
            return ret;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '(' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '|' as i32
        {
            cur = xmlNewDocElementContent(
                (*ctxt).myDoc,
                0 as *const xmlChar,
                XML_ELEMENT_CONTENT_PCDATA,
            );
            ret = cur;
            if ret.is_null() {
                return 0 as xmlElementContentPtr;
            }
        }
        while *(*(*ctxt).input).cur as std::ffi::c_int == '|' as i32
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            xmlNextChar(ctxt);
            if elem.is_null() {
                ret = xmlNewDocElementContent(
                    (*ctxt).myDoc,
                    0 as *const xmlChar,
                    XML_ELEMENT_CONTENT_OR,
                );
                if ret.is_null() {
                    return 0 as xmlElementContentPtr;
                }
                (*ret).c1 = cur as *mut _xmlElementContent;
                if !cur.is_null() {
                    (*cur).parent = ret as *mut _xmlElementContent;
                }
                cur = ret;
            } else {
                n = xmlNewDocElementContent(
                    (*ctxt).myDoc,
                    0 as *const xmlChar,
                    XML_ELEMENT_CONTENT_OR,
                );
                if n.is_null() {
                    return 0 as xmlElementContentPtr;
                }
                (*n).c1 = xmlNewDocElementContent((*ctxt).myDoc, elem, XML_ELEMENT_CONTENT_ELEMENT)
                    as *mut _xmlElementContent;
                if !((*n).c1).is_null() {
                    (*(*n).c1).parent = n as *mut _xmlElementContent;
                }
                (*cur).c2 = n as *mut _xmlElementContent;
                if !n.is_null() {
                    (*n).parent = cur as *mut _xmlElementContent;
                }
                cur = n;
            }
            xmlSkipBlankChars(ctxt);
            elem = xmlParseName(ctxt);
            if elem.is_null() {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_NAME_REQUIRED,
                    b"xmlParseElementMixedContentDecl : Name expected\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                xmlFreeDocElementContent((*ctxt).myDoc, ret);
                return 0 as xmlElementContentPtr;
            }
            xmlSkipBlankChars(ctxt);
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ')' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '*' as i32
        {
            if !elem.is_null() {
                (*cur).c2 =
                    xmlNewDocElementContent((*ctxt).myDoc, elem, XML_ELEMENT_CONTENT_ELEMENT)
                        as *mut _xmlElementContent;
                if !((*cur).c2).is_null() {
                    (*(*cur).c2).parent = cur as *mut _xmlElementContent;
                }
            }
            if !ret.is_null() {
                (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
            }
            if (*(*ctxt).input).id != inputchk {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"Element content declaration doesn't start and stop in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            (*ctxt).nbChars += 2 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 2 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
        } else {
            xmlFreeDocElementContent((*ctxt).myDoc, ret);
            xmlFatalErr(
                ctxt,
                XML_ERR_MIXED_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
            return 0 as xmlElementContentPtr;
        }
    } else {
        xmlFatalErr(ctxt, XML_ERR_PCDATA_REQUIRED, 0 as *const std::ffi::c_char);
    }
    return ret;
}
#[c2rust::src_loc = "6156:1"]
unsafe extern "C" fn xmlParseElementChildrenContentDeclPriv(
    mut ctxt: xmlParserCtxtPtr,
    mut inputchk: std::ffi::c_int,
    mut depth: std::ffi::c_int,
) -> xmlElementContentPtr {
    let mut ret: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut cur: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut last: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut op: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut elem: *const xmlChar = 0 as *const xmlChar;
    let mut type_0: xmlChar = 0 as xmlChar;
    if depth > 128 as std::ffi::c_int
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        || depth > 2048 as std::ffi::c_int
    {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_ELEMCONTENT_NOT_FINISHED,
            b"xmlParseElementChildrenContentDecl : depth %d too deep, use XML_PARSE_HUGE\n\0"
                as *const u8 as *const std::ffi::c_char,
            depth,
        );
        return 0 as xmlElementContentPtr;
    }
    xmlSkipBlankChars(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '(' as i32 {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        ret = xmlParseElementChildrenContentDeclPriv(ctxt, inputid, depth + 1 as std::ffi::c_int);
        cur = ret;
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
    } else {
        elem = xmlParseName(ctxt);
        if elem.is_null() {
            xmlFatalErr(
                ctxt,
                XML_ERR_ELEMCONTENT_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
            return 0 as xmlElementContentPtr;
        }
        ret = xmlNewDocElementContent((*ctxt).myDoc, elem, XML_ELEMENT_CONTENT_ELEMENT);
        cur = ret;
        if cur.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return 0 as xmlElementContentPtr;
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32 {
            (*cur).ocur = XML_ELEMENT_CONTENT_OPT;
            xmlNextChar(ctxt);
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '*' as i32 {
            (*cur).ocur = XML_ELEMENT_CONTENT_MULT;
            xmlNextChar(ctxt);
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '+' as i32 {
            (*cur).ocur = XML_ELEMENT_CONTENT_PLUS;
            xmlNextChar(ctxt);
        } else {
            (*cur).ocur = XML_ELEMENT_CONTENT_ONCE;
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
    }
    xmlSkipBlankChars(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    while *(*(*ctxt).input).cur as std::ffi::c_int != ')' as i32
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == ',' as i32 {
            if type_0 as std::ffi::c_int == 0 as std::ffi::c_int {
                type_0 = *(*(*ctxt).input).cur;
            } else if type_0 as std::ffi::c_int != *(*(*ctxt).input).cur as std::ffi::c_int {
                xmlFatalErrMsgInt(
                    ctxt,
                    XML_ERR_SEPARATOR_REQUIRED,
                    b"xmlParseElementChildrenContentDecl : '%c' expected\n\0" as *const u8
                        as *const std::ffi::c_char,
                    type_0 as std::ffi::c_int,
                );
                if !last.is_null() && last != ret {
                    xmlFreeDocElementContent((*ctxt).myDoc, last);
                }
                if !ret.is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, ret);
                }
                return 0 as xmlElementContentPtr;
            }
            xmlNextChar(ctxt);
            op = xmlNewDocElementContent(
                (*ctxt).myDoc,
                0 as *const xmlChar,
                XML_ELEMENT_CONTENT_SEQ,
            );
            if op.is_null() {
                if !last.is_null() && last != ret {
                    xmlFreeDocElementContent((*ctxt).myDoc, last);
                }
                xmlFreeDocElementContent((*ctxt).myDoc, ret);
                return 0 as xmlElementContentPtr;
            }
            if last.is_null() {
                (*op).c1 = ret as *mut _xmlElementContent;
                if !ret.is_null() {
                    (*ret).parent = op as *mut _xmlElementContent;
                }
                cur = op;
                ret = cur;
            } else {
                (*cur).c2 = op as *mut _xmlElementContent;
                if !op.is_null() {
                    (*op).parent = cur as *mut _xmlElementContent;
                }
                (*op).c1 = last as *mut _xmlElementContent;
                if !last.is_null() {
                    (*last).parent = op as *mut _xmlElementContent;
                }
                cur = op;
                last = 0 as xmlElementContentPtr;
            }
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '|' as i32 {
            if type_0 as std::ffi::c_int == 0 as std::ffi::c_int {
                type_0 = *(*(*ctxt).input).cur;
            } else if type_0 as std::ffi::c_int != *(*(*ctxt).input).cur as std::ffi::c_int {
                xmlFatalErrMsgInt(
                    ctxt,
                    XML_ERR_SEPARATOR_REQUIRED,
                    b"xmlParseElementChildrenContentDecl : '%c' expected\n\0" as *const u8
                        as *const std::ffi::c_char,
                    type_0 as std::ffi::c_int,
                );
                if !last.is_null() && last != ret {
                    xmlFreeDocElementContent((*ctxt).myDoc, last);
                }
                if !ret.is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, ret);
                }
                return 0 as xmlElementContentPtr;
            }
            xmlNextChar(ctxt);
            op =
                xmlNewDocElementContent((*ctxt).myDoc, 0 as *const xmlChar, XML_ELEMENT_CONTENT_OR);
            if op.is_null() {
                if !last.is_null() && last != ret {
                    xmlFreeDocElementContent((*ctxt).myDoc, last);
                }
                if !ret.is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, ret);
                }
                return 0 as xmlElementContentPtr;
            }
            if last.is_null() {
                (*op).c1 = ret as *mut _xmlElementContent;
                if !ret.is_null() {
                    (*ret).parent = op as *mut _xmlElementContent;
                }
                cur = op;
                ret = cur;
            } else {
                (*cur).c2 = op as *mut _xmlElementContent;
                if !op.is_null() {
                    (*op).parent = cur as *mut _xmlElementContent;
                }
                (*op).c1 = last as *mut _xmlElementContent;
                if !last.is_null() {
                    (*last).parent = op as *mut _xmlElementContent;
                }
                cur = op;
                last = 0 as xmlElementContentPtr;
            }
        } else {
            xmlFatalErr(
                ctxt,
                XML_ERR_ELEMCONTENT_NOT_FINISHED,
                0 as *const std::ffi::c_char,
            );
            if !last.is_null() && last != ret {
                xmlFreeDocElementContent((*ctxt).myDoc, last);
            }
            if !ret.is_null() {
                xmlFreeDocElementContent((*ctxt).myDoc, ret);
            }
            return 0 as xmlElementContentPtr;
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '(' as i32 {
            let mut inputid_0: std::ffi::c_int = (*(*ctxt).input).id;
            xmlNextChar(ctxt);
            xmlSkipBlankChars(ctxt);
            last = xmlParseElementChildrenContentDeclPriv(
                ctxt,
                inputid_0,
                depth + 1 as std::ffi::c_int,
            );
            xmlSkipBlankChars(ctxt);
        } else {
            elem = xmlParseName(ctxt);
            if elem.is_null() {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_ELEMCONTENT_NOT_STARTED,
                    0 as *const std::ffi::c_char,
                );
                if !ret.is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, ret);
                }
                return 0 as xmlElementContentPtr;
            }
            last = xmlNewDocElementContent((*ctxt).myDoc, elem, XML_ELEMENT_CONTENT_ELEMENT);
            if last.is_null() {
                if !ret.is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, ret);
                }
                return 0 as xmlElementContentPtr;
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32 {
                (*last).ocur = XML_ELEMENT_CONTENT_OPT;
                xmlNextChar(ctxt);
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == '*' as i32 {
                (*last).ocur = XML_ELEMENT_CONTENT_MULT;
                xmlNextChar(ctxt);
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == '+' as i32 {
                (*last).ocur = XML_ELEMENT_CONTENT_PLUS;
                xmlNextChar(ctxt);
            } else {
                (*last).ocur = XML_ELEMENT_CONTENT_ONCE;
            }
        }
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
    }
    if !cur.is_null() && !last.is_null() {
        (*cur).c2 = last as *mut _xmlElementContent;
        if !last.is_null() {
            (*last).parent = cur as *mut _xmlElementContent;
        }
    }
    if (*(*ctxt).input).id != inputchk {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_ENTITY_BOUNDARY,
            b"Element content declaration doesn't start and stop in the same entity\n\0"
                as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlNextChar(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32 {
        if !ret.is_null() {
            if (*ret).ocur as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_PLUS as std::ffi::c_int as std::ffi::c_uint
                || (*ret).ocur as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint
            {
                (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
            } else {
                (*ret).ocur = XML_ELEMENT_CONTENT_OPT;
            }
        }
        xmlNextChar(ctxt);
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '*' as i32 {
        if !ret.is_null() {
            (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
            cur = ret;
            while !cur.is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).c1).is_null()
                    && ((*(*cur).c1).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_OPT as std::ffi::c_int as std::ffi::c_uint
                        || (*(*cur).c1).ocur as std::ffi::c_uint
                            == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint)
                {
                    (*(*cur).c1).ocur = XML_ELEMENT_CONTENT_ONCE;
                }
                if !((*cur).c2).is_null()
                    && ((*(*cur).c2).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_OPT as std::ffi::c_int as std::ffi::c_uint
                        || (*(*cur).c2).ocur as std::ffi::c_uint
                            == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint)
                {
                    (*(*cur).c2).ocur = XML_ELEMENT_CONTENT_ONCE;
                }
                cur = (*cur).c2 as xmlElementContentPtr;
            }
        }
        xmlNextChar(ctxt);
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '+' as i32 {
        if !ret.is_null() {
            let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
            if (*ret).ocur as std::ffi::c_uint
                == XML_ELEMENT_CONTENT_OPT as std::ffi::c_int as std::ffi::c_uint
                || (*ret).ocur as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint
            {
                (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
            } else {
                (*ret).ocur = XML_ELEMENT_CONTENT_PLUS;
            }
            while !cur.is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_CONTENT_OR as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).c1).is_null()
                    && ((*(*cur).c1).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_OPT as std::ffi::c_int as std::ffi::c_uint
                        || (*(*cur).c1).ocur as std::ffi::c_uint
                            == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint)
                {
                    (*(*cur).c1).ocur = XML_ELEMENT_CONTENT_ONCE;
                    found = 1 as std::ffi::c_int;
                }
                if !((*cur).c2).is_null()
                    && ((*(*cur).c2).ocur as std::ffi::c_uint
                        == XML_ELEMENT_CONTENT_OPT as std::ffi::c_int as std::ffi::c_uint
                        || (*(*cur).c2).ocur as std::ffi::c_uint
                            == XML_ELEMENT_CONTENT_MULT as std::ffi::c_int as std::ffi::c_uint)
                {
                    (*(*cur).c2).ocur = XML_ELEMENT_CONTENT_ONCE;
                    found = 1 as std::ffi::c_int;
                }
                cur = (*cur).c2 as xmlElementContentPtr;
            }
            if found != 0 {
                (*ret).ocur = XML_ELEMENT_CONTENT_MULT;
            }
        }
        xmlNextChar(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6452:1"]
pub unsafe extern "C" fn xmlParseElementChildrenContentDecl(
    mut ctxt: xmlParserCtxtPtr,
    mut inputchk: std::ffi::c_int,
) -> xmlElementContentPtr {
    return xmlParseElementChildrenContentDeclPriv(ctxt, inputchk, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6472:1"]
pub unsafe extern "C" fn xmlParseElementContentDecl(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const xmlChar,
    mut result: *mut xmlElementContentPtr,
) -> std::ffi::c_int {
    let mut tree: xmlElementContentPtr = 0 as xmlElementContentPtr;
    let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
    let mut res: std::ffi::c_int = 0;
    *result = 0 as xmlElementContentPtr;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '(' as i32 {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_ELEMCONTENT_NOT_STARTED,
            b"xmlParseElementContentDecl : %s '(' expected\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlNextChar(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    xmlSkipBlankChars(ctxt);
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '#' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'P' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
    {
        tree = xmlParseElementMixedContentDecl(ctxt, inputid);
        res = XML_ELEMENT_TYPE_MIXED as std::ffi::c_int;
    } else {
        tree = xmlParseElementChildrenContentDeclPriv(ctxt, inputid, 1 as std::ffi::c_int);
        res = XML_ELEMENT_TYPE_ELEMENT as std::ffi::c_int;
    }
    xmlSkipBlankChars(ctxt);
    *result = tree;
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "6517:1"]
pub unsafe extern "C" fn xmlParseElementDecl(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ret: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut content: xmlElementContentPtr = 0 as xmlElementContentPtr;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'L' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'M' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
    {
        let mut inputid: std::ffi::c_int = (*(*ctxt).input).id;
        (*ctxt).nbChars += 9 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 9 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'ELEMENT'\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        name = xmlParseName(ctxt);
        if name.is_null() {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_NAME_REQUIRED,
                b"xmlParseElementDecl: no name for Element\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after the element name\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
        if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'M' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'P' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'T' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'Y' as i32
        {
            (*ctxt).nbChars += 5 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 5 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            ret = XML_ELEMENT_TYPE_EMPTY as std::ffi::c_int;
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == 'A' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'N' as i32
            && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'Y' as i32
        {
            (*ctxt).nbChars += 3 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 3 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            ret = XML_ELEMENT_TYPE_ANY as std::ffi::c_int;
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '(' as i32 {
            ret = xmlParseElementContentDecl(ctxt, name, &mut content);
        } else {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '%' as i32
                && (*ctxt).external == 0 as std::ffi::c_int
                && (*ctxt).inputNr == 1 as std::ffi::c_int
            {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_PEREF_IN_INT_SUBSET,
                    b"PEReference: forbidden within markup decl in internal subset\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            } else {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ELEMCONTENT_NOT_STARTED,
                    b"xmlParseElementDecl: 'EMPTY', 'ANY' or '(' expected\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            return -(1 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
            xmlFatalErr(ctxt, XML_ERR_GT_REQUIRED, 0 as *const std::ffi::c_char);
            if !content.is_null() {
                xmlFreeDocElementContent((*ctxt).myDoc, content);
            }
        } else {
            if inputid != (*(*ctxt).input).id {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"Element declaration doesn't start and stop in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
            if !((*ctxt).sax).is_null()
                && (*ctxt).disableSAX == 0
                && ((*(*ctxt).sax).elementDecl).is_some()
            {
                if !content.is_null() {
                    (*content).parent = 0 as *mut _xmlElementContent;
                }
                ((*(*ctxt).sax).elementDecl).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                    ret,
                    content,
                );
                if !content.is_null() && ((*content).parent).is_null() {
                    xmlFreeDocElementContent((*ctxt).myDoc, content);
                }
            } else if !content.is_null() {
                xmlFreeDocElementContent((*ctxt).myDoc, content);
            }
        }
    }
    return ret;
}
#[c2rust::src_loc = "6622:1"]
unsafe extern "C" fn xmlParseConditionalSections(mut ctxt: xmlParserCtxtPtr) {
    let mut id: std::ffi::c_int = (*(*ctxt).input).id;
    (*ctxt).nbChars += 3 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 3 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    xmlSkipBlankChars(ctxt);
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'L' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'U' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
    {
        (*ctxt).nbChars += 7 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 7 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '[' as i32 {
            xmlFatalErr(ctxt, XML_ERR_CONDSEC_INVALID, 0 as *const std::ffi::c_char);
            xmlHaltParser(ctxt);
            return;
        } else {
            if (*(*ctxt).input).id != id {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"All markup of the conditional section is not in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
        }
        if *__xmlParserDebugEntities() != 0 {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).filename).is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"%s(%d): \0" as *const u8 as *const std::ffi::c_char,
                    (*(*ctxt).input).filename,
                    (*(*ctxt).input).line,
                );
            }
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Entering INCLUDE Conditional Section\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlSkipBlankChars(ctxt);
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        while *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
            && (*(*(*ctxt).input).cur as std::ffi::c_int != ']' as i32
                || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    != ']' as i32
                || *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    != '>' as i32)
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            let mut check: *const xmlChar = (*(*ctxt).input).cur;
            let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
            if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '!' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '[' as i32
            {
                xmlParseConditionalSections(ctxt);
            } else {
                xmlParseMarkupDecl(ctxt);
            }
            xmlSkipBlankChars(ctxt);
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if !((*(*ctxt).input).cur == check
                && cons as std::ffi::c_ulong == (*(*ctxt).input).consumed)
            {
                continue;
            }
            xmlFatalErr(
                ctxt,
                XML_ERR_EXT_SUBSET_NOT_FINISHED,
                0 as *const std::ffi::c_char,
            );
            xmlHaltParser(ctxt);
            break;
        }
        if *__xmlParserDebugEntities() != 0 {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).filename).is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"%s(%d): \0" as *const u8 as *const std::ffi::c_char,
                    (*(*ctxt).input).filename,
                    (*(*ctxt).input).line,
                );
            }
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Leaving INCLUDE Conditional Section\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
        .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 'I' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'G' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'N' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'R' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
    {
        let mut state: std::ffi::c_int = 0;
        let mut instate: xmlParserInputState = XML_PARSER_START;
        let mut depth: std::ffi::c_int = 0 as std::ffi::c_int;
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '[' as i32 {
            xmlFatalErr(ctxt, XML_ERR_CONDSEC_INVALID, 0 as *const std::ffi::c_char);
            xmlHaltParser(ctxt);
            return;
        } else {
            if (*(*ctxt).input).id != id {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_ENTITY_BOUNDARY,
                    b"All markup of the conditional section is not in the same entity\n\0"
                        as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlNextChar(ctxt);
        }
        if *__xmlParserDebugEntities() != 0 {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).filename).is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"%s(%d): \0" as *const u8 as *const std::ffi::c_char,
                    (*(*ctxt).input).filename,
                    (*(*ctxt).input).line,
                );
            }
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Entering IGNORE Conditional Section\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        state = (*ctxt).disableSAX;
        instate = (*ctxt).instate;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
        (*ctxt).instate = XML_PARSER_IGNORE;
        while depth >= 0 as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '!' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '[' as i32
            {
                depth += 1;
                depth;
                (*ctxt).nbChars += 3 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 3 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == ']' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == ']' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '>' as i32
            {
                depth -= 1;
                if depth >= 0 as std::ffi::c_int {
                    (*ctxt).nbChars += 3 as std::ffi::c_long;
                    (*(*ctxt).input).cur =
                        ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                    (*(*ctxt).input).col += 3 as std::ffi::c_int;
                    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                    }
                }
            } else {
                xmlNextChar(ctxt);
            }
        }
        (*ctxt).disableSAX = state;
        (*ctxt).instate = instate;
        if *__xmlParserDebugEntities() != 0 {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).filename).is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"%s(%d): \0" as *const u8 as *const std::ffi::c_char,
                    (*(*ctxt).input).filename,
                    (*(*ctxt).input).line,
                );
            }
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Leaving IGNORE Conditional Section\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_CONDSEC_INVALID_KEYWORD,
            0 as *const std::ffi::c_char,
        );
        xmlHaltParser(ctxt);
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlFatalErr(
            ctxt,
            XML_ERR_CONDSEC_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
    } else {
        if (*(*ctxt).input).id != id {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_ENTITY_BOUNDARY,
                b"All markup of the conditional section is not in the same entity\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) <= (*(*ctxt).input).end
        {
            (*ctxt).nbChars += 3 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 3 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "6791:1"]
pub unsafe extern "C" fn xmlParseMarkupDecl(mut ctxt: xmlParserCtxtPtr) {
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32 {
        if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '!' as i32
        {
            match *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int {
                69 => {
                    if *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'L' as i32
                    {
                        xmlParseElementDecl(ctxt);
                    } else if *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'N' as i32
                    {
                        xmlParseEntityDecl(ctxt);
                    }
                }
                65 => {
                    xmlParseAttributeListDecl(ctxt);
                }
                78 => {
                    xmlParseNotationDecl(ctxt);
                }
                45 => {
                    xmlParseComment(ctxt);
                }
                _ => {}
            }
        } else if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '?' as i32
        {
            xmlParsePI(ctxt);
        }
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if (*ctxt).external == 0 as std::ffi::c_int && (*ctxt).inputNr > 1 as std::ffi::c_int {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '!' as i32
            && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == '[' as i32
        {
            xmlParseConditionalSections(ctxt);
        }
    }
    (*ctxt).instate = XML_PARSER_DTD;
}
#[no_mangle]
#[c2rust::src_loc = "6850:1"]
pub unsafe extern "C" fn xmlParseTextDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut version: *mut xmlChar = 0 as *mut xmlChar;
    let mut encoding: *const xmlChar = 0 as *const xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0xa as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0xd as std::ffi::c_int)
    {
        (*ctxt).nbChars += 5 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 5 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_XMLDECL_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return;
    }
    if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_SPACE_REQUIRED,
            b"Space needed after '<?xml'\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    version = xmlParseVersionInfo(ctxt);
    if version.is_null() {
        version = xmlCharStrdup(b"1.0\0" as *const u8 as *const std::ffi::c_char);
    } else if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_SPACE_REQUIRED,
            b"Space needed here\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    (*(*ctxt).input).version = version;
    encoding = xmlParseEncodingDecl(ctxt);
    if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int {
        return;
    }
    if encoding.is_null() && (*ctxt).errNo == XML_ERR_OK as std::ffi::c_int {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_MISSING_ENCODING,
            b"Missing encoding in text declaration\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlSkipBlankChars(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '>' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_XMLDECL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        xmlNextChar(ctxt);
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_XMLDECL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        while *(*(*ctxt).input).cur as std::ffi::c_int != 0
            && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
        {
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
            (*(*ctxt).input).cur;
        }
        xmlNextChar(ctxt);
    };
}
#[no_mangle]
#[c2rust::src_loc = "6925:1"]
pub unsafe extern "C" fn xmlParseExternalSubset(
    mut ctxt: xmlParserCtxtPtr,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    xmlDetectSAX2(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if ((*ctxt).encoding).is_null()
        && ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
            >= 4 as std::ffi::c_long
    {
        let mut start: [xmlChar; 4] = [0; 4];
        let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
    {
        xmlParseTextDecl(ctxt);
        if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int {
            xmlHaltParser(ctxt);
            return;
        }
    }
    if ((*ctxt).myDoc).is_null() {
        (*ctxt).myDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        if ((*ctxt).myDoc).is_null() {
            xmlErrMemory(
                ctxt,
                b"New Doc failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        (*(*ctxt).myDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    }
    if !((*ctxt).myDoc).is_null() && ((*(*ctxt).myDoc).intSubset).is_null() {
        xmlCreateIntSubset((*ctxt).myDoc, 0 as *const xmlChar, ExternalID, SystemID);
    }
    (*ctxt).instate = XML_PARSER_DTD;
    (*ctxt).external = 1 as std::ffi::c_int;
    xmlSkipBlankChars(ctxt);
    while *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '?' as i32
        || *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '!' as i32
        || *(*(*ctxt).input).cur as std::ffi::c_int == '%' as i32
    {
        let mut check: *const xmlChar = (*(*ctxt).input).cur;
        let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '!' as i32
            && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == '[' as i32
        {
            xmlParseConditionalSections(ctxt);
        } else {
            xmlParseMarkupDecl(ctxt);
        }
        xmlSkipBlankChars(ctxt);
        if !((*(*ctxt).input).cur == check
            && cons as std::ffi::c_ulong == (*(*ctxt).input).consumed)
        {
            continue;
        }
        xmlFatalErr(
            ctxt,
            XML_ERR_EXT_SUBSET_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        break;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(
            ctxt,
            XML_ERR_EXT_SUBSET_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "7005:1"]
pub unsafe extern "C" fn xmlParseReference(mut ctxt: xmlParserCtxtPtr) {
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut was_checked: std::ffi::c_int = 0;
    let mut list: xmlNodePtr = 0 as xmlNodePtr;
    let mut ret: xmlParserErrors = XML_ERR_OK;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '&' as i32 {
        return;
    }
    if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
        == '#' as i32
    {
        let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
        let mut out: [xmlChar; 16] = [0; 16];
        let mut hex: std::ffi::c_int =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int;
        let mut value: std::ffi::c_int = xmlParseCharRef(ctxt);
        if value == 0 as std::ffi::c_int {
            return;
        }
        if (*ctxt).charset != XML_CHAR_ENCODING_UTF8 as std::ffi::c_int {
            if value <= 0xff as std::ffi::c_int {
                out[0 as std::ffi::c_int as usize] = value as xmlChar;
                out[1 as std::ffi::c_int as usize] = 0 as xmlChar;
                if !((*ctxt).sax).is_null()
                    && ((*(*ctxt).sax).characters).is_some()
                    && (*ctxt).disableSAX == 0
                {
                    ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                        (*ctxt).userData,
                        out.as_mut_ptr(),
                        1 as std::ffi::c_int,
                    );
                }
            } else {
                if hex == 'x' as i32 || hex == 'X' as i32 {
                    snprintf(
                        out.as_mut_ptr() as *mut std::ffi::c_char,
                        ::core::mem::size_of::<[xmlChar; 16]>() as size_t,
                        b"#x%X\0" as *const u8 as *const std::ffi::c_char,
                        value,
                    );
                } else {
                    snprintf(
                        out.as_mut_ptr() as *mut std::ffi::c_char,
                        ::core::mem::size_of::<[xmlChar; 16]>() as size_t,
                        b"#%d\0" as *const u8 as *const std::ffi::c_char,
                        value,
                    );
                }
                if !((*ctxt).sax).is_null()
                    && ((*(*ctxt).sax).reference).is_some()
                    && (*ctxt).disableSAX == 0
                {
                    ((*(*ctxt).sax).reference).expect("non-null function pointer")(
                        (*ctxt).userData,
                        out.as_mut_ptr(),
                    );
                }
            }
        } else {
            if 0 as std::ffi::c_int == 1 as std::ffi::c_int {
                let fresh90 = i;
                i = i + 1;
                out[fresh90 as usize] = value as xmlChar;
            } else {
                i += xmlCopyCharMultiByte(&mut *out.as_mut_ptr().offset(i as isize), value);
            }
            out[i as usize] = 0 as xmlChar;
            if !((*ctxt).sax).is_null()
                && ((*(*ctxt).sax).characters).is_some()
                && (*ctxt).disableSAX == 0
            {
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    out.as_mut_ptr(),
                    i,
                );
            }
        }
        return;
    }
    ent = xmlParseEntityRef(ctxt);
    if ent.is_null() {
        return;
    }
    if (*ctxt).wellFormed == 0 {
        return;
    }
    was_checked = (*ent).checked;
    if ((*ent).name).is_null()
        || (*ent).etype as std::ffi::c_uint
            == XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        val = (*ent).content;
        if val.is_null() {
            return;
        }
        if !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).characters).is_some()
            && (*ctxt).disableSAX == 0
        {
            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                (*ctxt).userData,
                val,
                xmlStrlen(val),
            );
        }
        return;
    }
    if ((*ent).checked == 0 as std::ffi::c_int
        || ((*ent).children).is_null() && (*ctxt).options & XML_PARSE_NOENT as std::ffi::c_int != 0)
        && ((*ent).etype as std::ffi::c_uint
            != XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
            || (*ctxt).options
                & (XML_PARSE_NOENT as std::ffi::c_int | XML_PARSE_DTDVALID as std::ffi::c_int)
                != 0)
    {
        let mut oldnbent: std::ffi::c_ulong = (*ctxt).nbentities;
        let mut user_data: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
        if (*ctxt).userData == ctxt as *mut std::ffi::c_void {
            user_data = 0 as *mut std::ffi::c_void;
        } else {
            user_data = (*ctxt).userData;
        }
        if (*ent).etype as std::ffi::c_uint
            == XML_INTERNAL_GENERAL_ENTITY as std::ffi::c_int as std::ffi::c_uint
        {
            (*ctxt).depth += 1;
            (*ctxt).depth;
            ret = xmlParseBalancedChunkMemoryInternal(ctxt, (*ent).content, user_data, &mut list);
            (*ctxt).depth -= 1;
            (*ctxt).depth;
        } else if (*ent).etype as std::ffi::c_uint
            == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
        {
            (*ctxt).depth += 1;
            (*ctxt).depth;
            ret = xmlParseExternalEntityPrivate(
                (*ctxt).myDoc,
                ctxt,
                (*ctxt).sax as xmlSAXHandlerPtr,
                user_data,
                (*ctxt).depth,
                (*ent).URI,
                (*ent).ExternalID,
                &mut list,
            );
            (*ctxt).depth -= 1;
            (*ctxt).depth;
        } else {
            ret = XML_ERR_ENTITY_PE_INTERNAL;
            xmlErrMsgStr(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"invalid entity type found\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
            );
        }
        (*ent).checked = ((*ctxt).nbentities)
            .wrapping_sub(oldnbent)
            .wrapping_add(1 as std::ffi::c_ulong)
            .wrapping_mul(2 as std::ffi::c_ulong) as std::ffi::c_int;
        if !((*ent).content).is_null()
            && !(xmlStrchr((*ent).content, '<' as i32 as xmlChar)).is_null()
        {
            (*ent).checked |= 1 as std::ffi::c_int;
        }
        if ret as std::ffi::c_uint == XML_ERR_ENTITY_LOOP as std::ffi::c_int as std::ffi::c_uint {
            xmlFatalErr(ctxt, XML_ERR_ENTITY_LOOP, 0 as *const std::ffi::c_char);
            xmlFreeNodeList(list);
            return;
        }
        if xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t) != 0 {
            xmlFreeNodeList(list);
            return;
        }
        if ret as std::ffi::c_uint == XML_ERR_OK as std::ffi::c_int as std::ffi::c_uint
            && !list.is_null()
        {
            if ((*ent).etype as std::ffi::c_uint
                == XML_INTERNAL_GENERAL_ENTITY as std::ffi::c_int as std::ffi::c_uint
                || (*ent).etype as std::ffi::c_uint
                    == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint)
                && ((*ent).children).is_null()
            {
                (*ent).children = list as *mut _xmlNode;
                if (*ctxt).replaceEntities != 0 {
                    if (*list).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        && ((*list).next).is_null()
                        || (*ctxt).parseMode as std::ffi::c_uint
                            == XML_PARSE_READER as std::ffi::c_int as std::ffi::c_uint
                    {
                        (*list).parent = ent as xmlNodePtr as *mut _xmlNode;
                        list = 0 as xmlNodePtr;
                        (*ent).owner = 1 as std::ffi::c_int;
                    } else {
                        (*ent).owner = 0 as std::ffi::c_int;
                        while !list.is_null() {
                            (*list).parent = (*ctxt).node as *mut _xmlNode;
                            (*list).doc = (*ctxt).myDoc as *mut _xmlDoc;
                            if ((*list).next).is_null() {
                                (*ent).last = list as *mut _xmlNode;
                            }
                            list = (*list).next as xmlNodePtr;
                        }
                        list = (*ent).children as xmlNodePtr;
                        if (*ent).etype as std::ffi::c_uint
                            == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int
                                as std::ffi::c_uint
                        {
                            xmlAddEntityReference(ent, list, 0 as xmlNodePtr);
                        }
                    }
                } else {
                    (*ent).owner = 1 as std::ffi::c_int;
                    while !list.is_null() {
                        (*list).parent = ent as xmlNodePtr as *mut _xmlNode;
                        xmlSetTreeDoc(list, (*ent).doc as xmlDocPtr);
                        if ((*list).next).is_null() {
                            (*ent).last = list as *mut _xmlNode;
                        }
                        list = (*list).next as xmlNodePtr;
                    }
                }
            } else {
                xmlFreeNodeList(list);
                list = 0 as xmlNodePtr;
            }
        } else if ret as std::ffi::c_uint != XML_ERR_OK as std::ffi::c_int as std::ffi::c_uint
            && ret as std::ffi::c_uint
                != XML_WAR_UNDECLARED_ENTITY as std::ffi::c_int as std::ffi::c_uint
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNDECLARED_ENTITY,
                b"Entity '%s' failed to parse\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).name,
            );
            if !((*ent).content).is_null() {
                *((*ent).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
            }
            xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t);
        } else if !list.is_null() {
            xmlFreeNodeList(list);
            list = 0 as xmlNodePtr;
        }
        if (*ent).checked == 0 as std::ffi::c_int {
            (*ent).checked = 2 as std::ffi::c_int;
        }
        was_checked = 0 as std::ffi::c_int;
    } else if (*ent).checked != 1 as std::ffi::c_int {
        (*ctxt).nbentities = ((*ctxt).nbentities)
            .wrapping_add(((*ent).checked / 2 as std::ffi::c_int) as std::ffi::c_ulong);
    }
    if ((*ent).children).is_null() {
        if was_checked != 0 as std::ffi::c_int {
            let mut user_data_0: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
            if (*ctxt).userData == ctxt as *mut std::ffi::c_void {
                user_data_0 = 0 as *mut std::ffi::c_void;
            } else {
                user_data_0 = (*ctxt).userData;
            }
            if (*ent).etype as std::ffi::c_uint
                == XML_INTERNAL_GENERAL_ENTITY as std::ffi::c_int as std::ffi::c_uint
            {
                (*ctxt).depth += 1;
                (*ctxt).depth;
                ret = xmlParseBalancedChunkMemoryInternal(
                    ctxt,
                    (*ent).content,
                    user_data_0,
                    0 as *mut xmlNodePtr,
                );
                (*ctxt).depth -= 1;
                (*ctxt).depth;
            } else if (*ent).etype as std::ffi::c_uint
                == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
            {
                (*ctxt).depth += 1;
                (*ctxt).depth;
                ret = xmlParseExternalEntityPrivate(
                    (*ctxt).myDoc,
                    ctxt,
                    (*ctxt).sax as xmlSAXHandlerPtr,
                    user_data_0,
                    (*ctxt).depth,
                    (*ent).URI,
                    (*ent).ExternalID,
                    0 as *mut xmlNodePtr,
                );
                (*ctxt).depth -= 1;
                (*ctxt).depth;
            } else {
                ret = XML_ERR_ENTITY_PE_INTERNAL;
                xmlErrMsgStr(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"invalid entity type found\n\0" as *const u8 as *const std::ffi::c_char,
                    0 as *const xmlChar,
                );
            }
            if ret as std::ffi::c_uint == XML_ERR_ENTITY_LOOP as std::ffi::c_int as std::ffi::c_uint
            {
                xmlFatalErr(ctxt, XML_ERR_ENTITY_LOOP, 0 as *const std::ffi::c_char);
                return;
            }
        }
        if !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).reference).is_some()
            && (*ctxt).replaceEntities == 0 as std::ffi::c_int
            && (*ctxt).disableSAX == 0
        {
            ((*(*ctxt).sax).reference).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ent).name,
            );
        }
        return;
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).reference).is_some()
        && (*ctxt).replaceEntities == 0 as std::ffi::c_int
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).reference).expect("non-null function pointer")(
            (*ctxt).userData,
            (*ent).name,
        );
        return;
    }
    if (*ctxt).replaceEntities != 0 || ((*ent).children).is_null() {
        if !((*ctxt).node).is_null() && !((*ent).children).is_null() {
            if list.is_null() && (*ent).owner == 0 as std::ffi::c_int
                || (*ctxt).parseMode as std::ffi::c_uint
                    == XML_PARSE_READER as std::ffi::c_int as std::ffi::c_uint
            {
                let mut nw: xmlNodePtr = 0 as xmlNodePtr;
                let mut cur: xmlNodePtr = 0 as *mut xmlNode;
                let mut firstChild: xmlNodePtr = 0 as xmlNodePtr;
                (*ctxt).sizeentcopy = ((*ctxt).sizeentcopy)
                    .wrapping_add(((*ent).length + 5 as std::ffi::c_int) as std::ffi::c_ulong);
                if xmlParserEntityCheck(ctxt, 0 as size_t, ent, (*ctxt).sizeentcopy as size_t) != 0
                {
                    return;
                }
                cur = (*ent).children as xmlNodePtr;
                while !cur.is_null() {
                    nw = xmlDocCopyNode(cur, (*ctxt).myDoc, 1 as std::ffi::c_int);
                    if !nw.is_null() {
                        if ((*nw)._private).is_null() {
                            (*nw)._private = (*cur)._private;
                        }
                        if firstChild.is_null() {
                            firstChild = nw;
                        }
                        nw = xmlAddChild((*ctxt).node, nw);
                    }
                    if cur == (*ent).last {
                        if (*ctxt).parseMode as std::ffi::c_uint
                            == XML_PARSE_READER as std::ffi::c_int as std::ffi::c_uint
                            && !nw.is_null()
                            && (*nw).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            && ((*nw).children).is_null()
                        {
                            (*nw).extra = 1 as std::ffi::c_ushort;
                        }
                        break;
                    } else {
                        cur = (*cur).next as xmlNodePtr;
                    }
                }
                if (*ent).etype as std::ffi::c_uint
                    == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlAddEntityReference(ent, firstChild, nw);
                }
            } else if list.is_null() || (*ctxt).inputNr > 0 as std::ffi::c_int {
                let mut nw_0: xmlNodePtr = 0 as xmlNodePtr;
                let mut cur_0: xmlNodePtr = 0 as *mut xmlNode;
                let mut next: xmlNodePtr = 0 as *mut xmlNode;
                let mut last: xmlNodePtr = 0 as *mut xmlNode;
                let mut firstChild_0: xmlNodePtr = 0 as xmlNodePtr;
                (*ctxt).sizeentcopy = ((*ctxt).sizeentcopy)
                    .wrapping_add(((*ent).length + 5 as std::ffi::c_int) as std::ffi::c_ulong);
                if xmlParserEntityCheck(ctxt, 0 as size_t, ent, (*ctxt).sizeentcopy as size_t) != 0
                {
                    return;
                }
                cur_0 = (*ent).children as xmlNodePtr;
                (*ent).children = 0 as *mut _xmlNode;
                last = (*ent).last as xmlNodePtr;
                (*ent).last = 0 as *mut _xmlNode;
                while !cur_0.is_null() {
                    next = (*cur_0).next as xmlNodePtr;
                    (*cur_0).next = 0 as *mut _xmlNode;
                    (*cur_0).parent = 0 as *mut _xmlNode;
                    nw_0 = xmlDocCopyNode(cur_0, (*ctxt).myDoc, 1 as std::ffi::c_int);
                    if !nw_0.is_null() {
                        if ((*nw_0)._private).is_null() {
                            (*nw_0)._private = (*cur_0)._private;
                        }
                        if firstChild_0.is_null() {
                            firstChild_0 = cur_0;
                        }
                        xmlAddChild(ent as xmlNodePtr, nw_0);
                        xmlAddChild((*ctxt).node, cur_0);
                    }
                    if cur_0 == last {
                        break;
                    }
                    cur_0 = next;
                }
                if (*ent).owner == 0 as std::ffi::c_int {
                    (*ent).owner = 1 as std::ffi::c_int;
                }
                if (*ent).etype as std::ffi::c_uint
                    == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlAddEntityReference(ent, firstChild_0, nw_0);
                }
            } else {
                let mut nbktext: *const xmlChar = 0 as *const xmlChar;
                nbktext = xmlDictLookup(
                    (*ctxt).dict,
                    b"nbktext\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    -(1 as std::ffi::c_int),
                );
                if (*(*ent).children).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    (*(*ent).children).name = nbktext;
                }
                if (*ent).last != (*ent).children
                    && (*(*ent).last).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    (*(*ent).last).name = nbktext;
                }
                xmlAddChildList((*ctxt).node, (*ent).children as xmlNodePtr);
            }
            (*ctxt).nodemem = 0 as std::ffi::c_int;
            (*ctxt).nodelen = 0 as std::ffi::c_int;
            return;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "7457:1"]
pub unsafe extern "C" fn xmlParseEntityRef(mut ctxt: xmlParserCtxtPtr) -> xmlEntityPtr {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ent: xmlEntityPtr = 0 as xmlEntityPtr;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as xmlEntityPtr;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '&' as i32 {
        return 0 as xmlEntityPtr;
    }
    xmlNextChar(ctxt);
    name = xmlParseName(ctxt);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"xmlParseEntityRef: no name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlEntityPtr;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ENTITYREF_SEMICOL_MISSING,
            0 as *const std::ffi::c_char,
        );
        return 0 as xmlEntityPtr;
    }
    xmlNextChar(ctxt);
    if (*ctxt).options & XML_PARSE_OLDSAX as std::ffi::c_int == 0 as std::ffi::c_int {
        ent = xmlGetPredefinedEntity(name);
        if !ent.is_null() {
            return ent;
        }
    }
    (*ctxt).nbentities = ((*ctxt).nbentities).wrapping_add(1);
    (*ctxt).nbentities;
    if !((*ctxt).sax).is_null() {
        if ((*(*ctxt).sax).getEntity).is_some() {
            ent = ((*(*ctxt).sax).getEntity).expect("non-null function pointer")(
                (*ctxt).userData,
                name,
            );
        }
        if (*ctxt).wellFormed == 1 as std::ffi::c_int
            && ent.is_null()
            && (*ctxt).options & XML_PARSE_OLDSAX as std::ffi::c_int != 0
        {
            ent = xmlGetPredefinedEntity(name);
        }
        if (*ctxt).wellFormed == 1 as std::ffi::c_int
            && ent.is_null()
            && (*ctxt).userData == ctxt as *mut std::ffi::c_void
        {
            ent = xmlSAX2GetEntity(ctxt as *mut std::ffi::c_void, name);
        }
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as xmlEntityPtr;
    }
    if ent.is_null() {
        if (*ctxt).standalone == 1 as std::ffi::c_int
            || (*ctxt).hasExternalSubset == 0 as std::ffi::c_int
                && (*ctxt).hasPErefs == 0 as std::ffi::c_int
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNDECLARED_ENTITY,
                b"Entity '%s' not defined\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
        } else {
            xmlErrMsgStr(
                ctxt,
                XML_WAR_UNDECLARED_ENTITY,
                b"Entity '%s' not defined\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
            if (*ctxt).inSubset == 0 as std::ffi::c_int
                && !((*ctxt).sax).is_null()
                && ((*(*ctxt).sax).reference).is_some()
            {
                ((*(*ctxt).sax).reference).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                );
            }
        }
        xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t);
        (*ctxt).valid = 0 as std::ffi::c_int;
    } else if (*ent).etype as std::ffi::c_uint
        == XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_UNPARSED_ENTITY,
            b"Entity reference to unparsed entity %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
        );
    } else if (*ctxt).instate as std::ffi::c_int == XML_PARSER_ATTRIBUTE_VALUE as std::ffi::c_int
        && (*ent).etype as std::ffi::c_uint
            == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_ENTITY_IS_EXTERNAL,
            b"Attribute references external entity '%s'\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
    } else if (*ctxt).instate as std::ffi::c_int == XML_PARSER_ATTRIBUTE_VALUE as std::ffi::c_int
        && !ent.is_null()
        && (*ent).etype as std::ffi::c_uint
            != XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*ent).checked & 1 as std::ffi::c_int != 0 || (*ent).checked == 0 as std::ffi::c_int)
            && !((*ent).content).is_null()
            && !(xmlStrchr((*ent).content, '<' as i32 as xmlChar)).is_null()
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_LT_IN_ATTRIBUTE,
                b"'<' in entity '%s' is not allowed in attributes values\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
            );
        }
    } else {
        match (*ent).etype as std::ffi::c_uint {
            4 | 5 => {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_ENTITY_IS_PARAMETER,
                    b"Attempt to reference the parameter entity '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                );
            }
            _ => {}
        }
    }
    return ent;
}
#[c2rust::src_loc = "7644:1"]
unsafe extern "C" fn xmlParseStringEntityRef(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *mut *const xmlChar,
) -> xmlEntityPtr {
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut ptr: *const xmlChar = 0 as *const xmlChar;
    let mut cur: xmlChar = 0;
    let mut ent: xmlEntityPtr = 0 as xmlEntityPtr;
    if str.is_null() || (*str).is_null() {
        return 0 as xmlEntityPtr;
    }
    ptr = *str;
    cur = *ptr;
    if cur as std::ffi::c_int != '&' as i32 {
        return 0 as xmlEntityPtr;
    }
    ptr = ptr.offset(1);
    ptr;
    name = xmlParseStringName(ctxt, &mut ptr);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"xmlParseStringEntityRef: no name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        *str = ptr;
        return 0 as xmlEntityPtr;
    }
    if *ptr as std::ffi::c_int != ';' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ENTITYREF_SEMICOL_MISSING,
            0 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        *str = ptr;
        return 0 as xmlEntityPtr;
    }
    ptr = ptr.offset(1);
    ptr;
    if (*ctxt).options & XML_PARSE_OLDSAX as std::ffi::c_int == 0 as std::ffi::c_int {
        ent = xmlGetPredefinedEntity(name);
        if !ent.is_null() {
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            *str = ptr;
            return ent;
        }
    }
    (*ctxt).nbentities = ((*ctxt).nbentities).wrapping_add(1);
    (*ctxt).nbentities;
    if !((*ctxt).sax).is_null() {
        if ((*(*ctxt).sax).getEntity).is_some() {
            ent = ((*(*ctxt).sax).getEntity).expect("non-null function pointer")(
                (*ctxt).userData,
                name,
            );
        }
        if ent.is_null() && (*ctxt).options & XML_PARSE_OLDSAX as std::ffi::c_int != 0 {
            ent = xmlGetPredefinedEntity(name);
        }
        if ent.is_null() && (*ctxt).userData == ctxt as *mut std::ffi::c_void {
            ent = xmlSAX2GetEntity(ctxt as *mut std::ffi::c_void, name);
        }
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        return 0 as xmlEntityPtr;
    }
    if ent.is_null() {
        if (*ctxt).standalone == 1 as std::ffi::c_int
            || (*ctxt).hasExternalSubset == 0 as std::ffi::c_int
                && (*ctxt).hasPErefs == 0 as std::ffi::c_int
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNDECLARED_ENTITY,
                b"Entity '%s' not defined\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
        } else {
            xmlErrMsgStr(
                ctxt,
                XML_WAR_UNDECLARED_ENTITY,
                b"Entity '%s' not defined\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
        }
        xmlParserEntityCheck(ctxt, 0 as size_t, ent, 0 as size_t);
    } else if (*ent).etype as std::ffi::c_uint
        == XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_UNPARSED_ENTITY,
            b"Entity reference to unparsed entity %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
        );
    } else if (*ctxt).instate as std::ffi::c_int == XML_PARSER_ATTRIBUTE_VALUE as std::ffi::c_int
        && (*ent).etype as std::ffi::c_uint
            == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_ENTITY_IS_EXTERNAL,
            b"Attribute references external entity '%s'\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
    } else if (*ctxt).instate as std::ffi::c_int == XML_PARSER_ATTRIBUTE_VALUE as std::ffi::c_int
        && !ent.is_null()
        && !((*ent).content).is_null()
        && (*ent).etype as std::ffi::c_uint
            != XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int as std::ffi::c_uint
        && !(xmlStrchr((*ent).content, '<' as i32 as xmlChar)).is_null()
    {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_LT_IN_ATTRIBUTE,
            b"'<' in entity '%s' is not allowed in attributes values\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
    } else {
        match (*ent).etype as std::ffi::c_uint {
            4 | 5 => {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_ENTITY_IS_PARAMETER,
                    b"Attempt to reference the parameter entity '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                );
            }
            _ => {}
        }
    }
    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
    *str = ptr;
    return ent;
}
#[no_mangle]
#[c2rust::src_loc = "7838:1"]
pub unsafe extern "C" fn xmlParsePEReference(mut ctxt: xmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut entity: xmlEntityPtr = 0 as xmlEntityPtr;
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '%' as i32 {
        return;
    }
    xmlNextChar(ctxt);
    name = xmlParseName(ctxt);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_PEREF_NO_NAME,
            b"PEReference: no name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if *__xmlParserDebugEntities() != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"PEReference: %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
        );
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_PEREF_SEMICOL_MISSING,
            0 as *const std::ffi::c_char,
        );
        return;
    }
    xmlNextChar(ctxt);
    (*ctxt).nbentities = ((*ctxt).nbentities).wrapping_add(1);
    (*ctxt).nbentities;
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).getParameterEntity).is_some() {
        entity = ((*(*ctxt).sax).getParameterEntity).expect("non-null function pointer")(
            (*ctxt).userData,
            name,
        );
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if entity.is_null() {
        if (*ctxt).standalone == 1 as std::ffi::c_int
            || (*ctxt).hasExternalSubset == 0 as std::ffi::c_int
                && (*ctxt).hasPErefs == 0 as std::ffi::c_int
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNDECLARED_ENTITY,
                b"PEReference: %%%s; not found\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
        } else {
            if (*ctxt).validate != 0 && ((*ctxt).vctxt.error).is_some() {
                xmlValidityError(
                    ctxt,
                    XML_WAR_UNDECLARED_ENTITY,
                    b"PEReference: %%%s; not found\n\0" as *const u8 as *const std::ffi::c_char,
                    name,
                    0 as *const xmlChar,
                );
            } else {
                xmlWarningMsg(
                    ctxt,
                    XML_WAR_UNDECLARED_ENTITY,
                    b"PEReference: %%%s; not found\n\0" as *const u8 as *const std::ffi::c_char,
                    name,
                    0 as *const xmlChar,
                );
            }
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
        xmlParserEntityCheck(ctxt, 0 as size_t, 0 as xmlEntityPtr, 0 as size_t);
    } else if (*entity).etype as std::ffi::c_uint
        != XML_INTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
        && (*entity).etype as std::ffi::c_uint
            != XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlWarningMsg(
            ctxt,
            XML_WAR_UNDECLARED_ENTITY,
            b"Internal: %%%s; is not a parameter entity\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
    } else {
        let mut start: [xmlChar; 4] = [0; 4];
        let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
        if (*entity).etype as std::ffi::c_uint
            == XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
            && (*ctxt).options & XML_PARSE_NOENT as std::ffi::c_int == 0 as std::ffi::c_int
            && (*ctxt).options & XML_PARSE_DTDVALID as std::ffi::c_int == 0 as std::ffi::c_int
            && (*ctxt).options & XML_PARSE_DTDLOAD as std::ffi::c_int == 0 as std::ffi::c_int
            && (*ctxt).options & XML_PARSE_DTDATTR as std::ffi::c_int == 0 as std::ffi::c_int
            && (*ctxt).replaceEntities == 0 as std::ffi::c_int
            && (*ctxt).validate == 0 as std::ffi::c_int
        {
            return;
        }
        input = xmlNewEntityInputStream(ctxt, entity);
        if xmlPushInput(ctxt, input) < 0 as std::ffi::c_int {
            xmlFreeInputStream(input);
            return;
        }
        if (*entity).etype as std::ffi::c_uint
            == XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
        {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return;
            }
            if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
                >= 4 as std::ffi::c_long
            {
                start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
                start[1 as std::ffi::c_int as usize] =
                    *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                start[2 as std::ffi::c_int as usize] =
                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                start[3 as std::ffi::c_int as usize] =
                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
                if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
                    xmlSwitchEncoding(ctxt, enc);
                }
            }
            if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == '<' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '?' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'x' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'm' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'l' as i32
                && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                    as std::ffi::c_int
                    == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int
                        <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                        && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            <= 0xa as std::ffi::c_int
                    || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 0xd as std::ffi::c_int)
            {
                xmlParseTextDecl(ctxt);
            }
        }
    }
    (*ctxt).hasPErefs = 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "7983:1"]
unsafe extern "C" fn xmlLoadEntityContent(
    mut ctxt: xmlParserCtxtPtr,
    mut entity: xmlEntityPtr,
) -> std::ffi::c_int {
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlBufferPtr = 0 as *mut xmlBuffer;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null()
        || entity.is_null()
        || (*entity).etype as std::ffi::c_uint
            != XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
            && (*entity).etype as std::ffi::c_uint
                != XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
        || !((*entity).content).is_null()
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"xmlLoadEntityContent parameter error\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if *__xmlParserDebugEntities() != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Reading %s entity content input\n\0" as *const u8 as *const std::ffi::c_char,
            (*entity).name,
        );
    }
    buf = xmlBufferCreate();
    if buf.is_null() {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"xmlLoadEntityContent parameter error\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    input = xmlNewEntityInputStream(ctxt, entity);
    if input.is_null() {
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"xmlLoadEntityContent input error\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufferFree(buf);
        return -(1 as std::ffi::c_int);
    }
    if xmlPushInput(ctxt, input) < 0 as std::ffi::c_int {
        xmlBufferFree(buf);
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    c = xmlCurrentChar(ctxt, &mut l);
    while (*ctxt).input == input
        && (*(*ctxt).input).cur < (*(*ctxt).input).end
        && (if c < 0x100 as std::ffi::c_int {
            (0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= c) as std::ffi::c_int
        } else {
            (0x100 as std::ffi::c_int <= c && c <= 0xd7ff as std::ffi::c_int
                || 0xe000 as std::ffi::c_int <= c && c <= 0xfffd as std::ffi::c_int
                || 0x10000 as std::ffi::c_int <= c && c <= 0x10ffff as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
    {
        xmlBufferAdd(buf, (*(*ctxt).input).cur, l);
        let fresh91 = count;
        count = count + 1;
        if fresh91 > XML_PARSER_CHUNK_SIZE {
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                xmlBufferFree(buf);
                return -(1 as std::ffi::c_int);
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        c = xmlCurrentChar(ctxt, &mut l);
        if c == 0 as std::ffi::c_int {
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                xmlBufferFree(buf);
                return -(1 as std::ffi::c_int);
            }
            c = xmlCurrentChar(ctxt, &mut l);
        }
    }
    if (*ctxt).input == input && (*(*ctxt).input).cur >= (*(*ctxt).input).end {
        xmlPopInput(ctxt);
    } else if if c < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
            || c == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= c) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= c && c <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= c && c <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= c && c <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } == 0
    {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INVALID_CHAR,
            b"xmlLoadEntityContent: invalid char value %d\n\0" as *const u8
                as *const std::ffi::c_char,
            c,
        );
        xmlBufferFree(buf);
        return -(1 as std::ffi::c_int);
    }
    (*entity).content = (*buf).content;
    (*buf).content = 0 as *mut xmlChar;
    xmlBufferFree(buf);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8100:1"]
unsafe extern "C" fn xmlParseStringPEReference(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *mut *const xmlChar,
) -> xmlEntityPtr {
    let mut ptr: *const xmlChar = 0 as *const xmlChar;
    let mut cur: xmlChar = 0;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut entity: xmlEntityPtr = 0 as xmlEntityPtr;
    if str.is_null() || (*str).is_null() {
        return 0 as xmlEntityPtr;
    }
    ptr = *str;
    cur = *ptr;
    if cur as std::ffi::c_int != '%' as i32 {
        return 0 as xmlEntityPtr;
    }
    ptr = ptr.offset(1);
    ptr;
    name = xmlParseStringName(ctxt, &mut ptr);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"xmlParseStringPEReference: no name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        *str = ptr;
        return 0 as xmlEntityPtr;
    }
    cur = *ptr;
    if cur as std::ffi::c_int != ';' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ENTITYREF_SEMICOL_MISSING,
            0 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        *str = ptr;
        return 0 as xmlEntityPtr;
    }
    ptr = ptr.offset(1);
    ptr;
    (*ctxt).nbentities = ((*ctxt).nbentities).wrapping_add(1);
    (*ctxt).nbentities;
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).getParameterEntity).is_some() {
        entity = ((*(*ctxt).sax).getParameterEntity).expect("non-null function pointer")(
            (*ctxt).userData,
            name,
        );
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        *str = ptr;
        return 0 as xmlEntityPtr;
    }
    if entity.is_null() {
        if (*ctxt).standalone == 1 as std::ffi::c_int
            || (*ctxt).hasExternalSubset == 0 as std::ffi::c_int
                && (*ctxt).hasPErefs == 0 as std::ffi::c_int
        {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNDECLARED_ENTITY,
                b"PEReference: %%%s; not found\n\0" as *const u8 as *const std::ffi::c_char,
                name,
            );
        } else {
            xmlWarningMsg(
                ctxt,
                XML_WAR_UNDECLARED_ENTITY,
                b"PEReference: %%%s; not found\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                0 as *const xmlChar,
            );
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
        xmlParserEntityCheck(ctxt, 0 as size_t, 0 as xmlEntityPtr, 0 as size_t);
    } else if (*entity).etype as std::ffi::c_uint
        != XML_INTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
        && (*entity).etype as std::ffi::c_uint
            != XML_EXTERNAL_PARAMETER_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        xmlWarningMsg(
            ctxt,
            XML_WAR_UNDECLARED_ENTITY,
            b"%%%s; is not a parameter entity\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
    }
    (*ctxt).hasPErefs = 1 as std::ffi::c_int;
    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
    *str = ptr;
    return entity;
}
#[no_mangle]
#[c2rust::src_loc = "8203:1"]
pub unsafe extern "C" fn xmlParseDocTypeDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ExternalID: *mut xmlChar = 0 as *mut xmlChar;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    (*ctxt).nbChars += 9 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 9 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    xmlSkipBlankChars(ctxt);
    name = xmlParseName(ctxt);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"xmlParseDocTypeDecl : no DOCTYPE name !\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    (*ctxt).intSubName = name;
    xmlSkipBlankChars(ctxt);
    URI = xmlParseExternalID(ctxt, &mut ExternalID, 1 as std::ffi::c_int);
    if !URI.is_null() || !ExternalID.is_null() {
        (*ctxt).hasExternalSubset = 1 as std::ffi::c_int;
    }
    (*ctxt).extSubURI = URI;
    (*ctxt).extSubSystem = ExternalID;
    xmlSkipBlankChars(ctxt);
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).internalSubset).is_some()
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).internalSubset).expect("non-null function pointer")(
            (*ctxt).userData,
            name,
            ExternalID,
            URI,
        );
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '[' as i32 {
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_DOCTYPE_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
    }
    xmlNextChar(ctxt);
}
#[c2rust::src_loc = "8275:1"]
unsafe extern "C" fn xmlParseInternalSubset(mut ctxt: xmlParserCtxtPtr) {
    if *(*(*ctxt).input).cur as std::ffi::c_int == '[' as i32 {
        let mut baseInputNr: std::ffi::c_int = (*ctxt).inputNr;
        (*ctxt).instate = XML_PARSER_DTD;
        xmlNextChar(ctxt);
        while (*(*(*ctxt).input).cur as std::ffi::c_int != ']' as i32
            || (*ctxt).inputNr > baseInputNr)
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            let mut check: *const xmlChar = (*(*ctxt).input).cur;
            let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
            xmlSkipBlankChars(ctxt);
            xmlParseMarkupDecl(ctxt);
            xmlParsePEReference(ctxt);
            if !((*(*ctxt).input).cur == check
                && cons as std::ffi::c_ulong == (*(*ctxt).input).consumed)
            {
                continue;
            }
            xmlFatalErr(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"xmlParseInternalSubset: error detected in Markup declaration\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            if !((*ctxt).inputNr > baseInputNr) {
                break;
            }
            xmlPopInput(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ']' as i32 {
            xmlNextChar(ctxt);
            xmlSkipBlankChars(ctxt);
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_DOCTYPE_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        return;
    }
    xmlNextChar(ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "8357:1"]
pub unsafe extern "C" fn xmlParseAttribute(
    mut ctxt: xmlParserCtxtPtr,
    mut value: *mut *mut xmlChar,
) -> *const xmlChar {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    *value = 0 as *mut xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    name = xmlParseName(ctxt);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"error parsing attribute name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    xmlSkipBlankChars(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '=' as i32 {
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        val = xmlParseAttValue(ctxt);
        (*ctxt).instate = XML_PARSER_CONTENT;
    } else {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_ATTRIBUTE_WITHOUT_VALUE,
            b"Specification mandates value for attribute %s\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
        return 0 as *const xmlChar;
    }
    if (*ctxt).pedantic != 0
        && xmlStrEqual(
            name,
            b"xml:lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        if xmlCheckLanguageID(val) == 0 {
            xmlWarningMsg(
                ctxt,
                XML_WAR_LANG_VALUE,
                b"Malformed value for xml:lang : %s\n\0" as *const u8 as *const std::ffi::c_char,
                val,
                0 as *const xmlChar,
            );
        }
    }
    if xmlStrEqual(
        name,
        b"xml:space\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        if xmlStrEqual(
            val,
            b"default\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *(*ctxt).space = 0 as std::ffi::c_int;
        } else if xmlStrEqual(
            val,
            b"preserve\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *(*ctxt).space = 1 as std::ffi::c_int;
        } else {
            xmlWarningMsg(
                ctxt,
                XML_WAR_SPACE_VALUE,
                b"Invalid value \"%s\" for xml:space : \"default\" or \"preserve\" expected\n\0"
                    as *const u8 as *const std::ffi::c_char,
                val,
                0 as *const xmlChar,
            );
        }
    }
    *value = val;
    return name;
}
#[no_mangle]
#[c2rust::src_loc = "8446:1"]
pub unsafe extern "C" fn xmlParseStartTag(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut current_block: u64;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut attname: *const xmlChar = 0 as *const xmlChar;
    let mut attvalue: *mut xmlChar = 0 as *mut xmlChar;
    let mut atts: *mut *const xmlChar = (*ctxt).atts;
    let mut nbatts: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut maxatts: std::ffi::c_int = (*ctxt).maxatts;
    let mut i: std::ffi::c_int = 0;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32 {
        return 0 as *const xmlChar;
    }
    (*(*ctxt).input).col += 1;
    (*(*ctxt).input).col;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
    (*(*ctxt).input).cur;
    (*ctxt).nbChars += 1;
    (*ctxt).nbChars;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    name = xmlParseName(ctxt);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"xmlParseStartTag: invalid element name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    xmlSkipBlankChars(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    while *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
        && (*(*(*ctxt).input).cur as std::ffi::c_int != '/' as i32
            || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                != '>' as i32)
        && (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
    {
        let mut q: *const xmlChar = (*(*ctxt).input).cur;
        let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
        attname = xmlParseAttribute(ctxt, &mut attvalue);
        if !attname.is_null() && !attvalue.is_null() {
            i = 0 as std::ffi::c_int;
            loop {
                if !(i < nbatts) {
                    current_block = 14401909646449704462;
                    break;
                }
                if xmlStrEqual(*atts.offset(i as isize), attname) != 0 {
                    xmlErrAttributeDup(ctxt, 0 as *const xmlChar, attname);
                    xmlFree.expect("non-null function pointer")(attvalue as *mut std::ffi::c_void);
                    current_block = 17459506348874717007;
                    break;
                } else {
                    i += 2 as std::ffi::c_int;
                }
            }
            match current_block {
                17459506348874717007 => {}
                _ => {
                    if atts.is_null() {
                        maxatts = 22 as std::ffi::c_int;
                        atts = xmlMalloc.expect("non-null function pointer")(
                            (maxatts as size_t)
                                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
                        ) as *mut *const xmlChar;
                        if atts.is_null() {
                            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                            if !attvalue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    attvalue as *mut std::ffi::c_void,
                                );
                            }
                            current_block = 17459506348874717007;
                        } else {
                            (*ctxt).atts = atts;
                            (*ctxt).maxatts = maxatts;
                            current_block = 14072441030219150333;
                        }
                    } else if nbatts + 4 as std::ffi::c_int > maxatts {
                        let mut n: *mut *const xmlChar = 0 as *mut *const xmlChar;
                        maxatts *= 2 as std::ffi::c_int;
                        n = xmlRealloc.expect("non-null function pointer")(
                            atts as *mut std::ffi::c_void,
                            (maxatts as size_t)
                                .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
                        ) as *mut *const xmlChar;
                        if n.is_null() {
                            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                            if !attvalue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    attvalue as *mut std::ffi::c_void,
                                );
                            }
                            current_block = 17459506348874717007;
                        } else {
                            atts = n;
                            (*ctxt).atts = atts;
                            (*ctxt).maxatts = maxatts;
                            current_block = 14072441030219150333;
                        }
                    } else {
                        current_block = 14072441030219150333;
                    }
                    match current_block {
                        17459506348874717007 => {}
                        _ => {
                            let fresh92 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh93 = *atts.offset(fresh92 as isize);
                            *fresh93 = attname;
                            let fresh94 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh95 = *atts.offset(fresh94 as isize);
                            *fresh95 = attvalue;
                            let ref mut fresh96 = *atts.offset(nbatts as isize);
                            *fresh96 = 0 as *const xmlChar;
                            let ref mut fresh97 =
                                *atts.offset((nbatts + 1 as std::ffi::c_int) as isize);
                            *fresh97 = 0 as *const xmlChar;
                        }
                    }
                }
            }
        } else if !attvalue.is_null() {
            xmlFree.expect("non-null function pointer")(attvalue as *mut std::ffi::c_void);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '>' as i32
        {
            break;
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"attributes construct error\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if cons as std::ffi::c_ulong == (*(*ctxt).input).consumed
            && q == (*(*ctxt).input).cur
            && attname.is_null()
            && attvalue.is_null()
        {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"xmlParseStartTag: problem parsing attributes\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            break;
        } else {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                    > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            {
                xmlSHRINK(ctxt);
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
        }
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).startElement).is_some()
        && (*ctxt).disableSAX == 0
    {
        if nbatts > 0 as std::ffi::c_int {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                name,
                atts,
            );
        } else {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                name,
                0 as *mut *const xmlChar,
            );
        }
    }
    if !atts.is_null() {
        i = 1 as std::ffi::c_int;
        while i < nbatts {
            if !(*atts.offset(i as isize)).is_null() {
                xmlFree.expect("non-null function pointer")(
                    *atts.offset(i as isize) as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            i += 2 as std::ffi::c_int;
        }
    }
    return name;
}
#[c2rust::src_loc = "8588:1"]
unsafe extern "C" fn xmlParseEndTag1(mut ctxt: xmlParserCtxtPtr, mut line: std::ffi::c_int) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
        || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != '/' as i32
    {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_LTSLASH_REQUIRED,
            b"xmlParseEndTag: '</' not found\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    (*ctxt).nbChars += 2 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 2 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    name = xmlParseNameAndCompare(ctxt, (*ctxt).name);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    xmlSkipBlankChars(ctxt);
    if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        || *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
    {
        xmlFatalErr(ctxt, XML_ERR_GT_REQUIRED, 0 as *const std::ffi::c_char);
    } else {
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
        (*(*ctxt).input).cur;
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    }
    if name != 1 as std::ffi::c_int as *mut xmlChar as *const xmlChar {
        if name.is_null() {
            name = b"unparseable\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
        }
        xmlFatalErrMsgStrIntStr(
            ctxt,
            XML_ERR_TAG_NAME_MISMATCH,
            b"Opening and ending tag mismatch: %s line %d and %s\n\0" as *const u8
                as *const std::ffi::c_char,
            (*ctxt).name,
            line,
            name,
        );
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
            (*ctxt).userData,
            (*ctxt).name,
        );
    }
    namePop(ctxt);
    spacePop(ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "8650:1"]
pub unsafe extern "C" fn xmlParseEndTag(mut ctxt: xmlParserCtxtPtr) {
    xmlParseEndTag1(ctxt, 0 as std::ffi::c_int);
}
#[c2rust::src_loc = "8672:1"]
unsafe extern "C" fn xmlGetNamespace(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *const xmlChar,
) -> *const xmlChar {
    let mut i: std::ffi::c_int = 0;
    if prefix == (*ctxt).str_xml {
        return (*ctxt).str_xml_ns;
    }
    i = (*ctxt).nsNr - 2 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        if *((*ctxt).nsTab).offset(i as isize) == prefix {
            if prefix.is_null()
                && **((*ctxt).nsTab).offset((i + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                return 0 as *const xmlChar;
            }
            return *((*ctxt).nsTab).offset((i + 1 as std::ffi::c_int) as isize);
        }
        i -= 2 as std::ffi::c_int;
    }
    return 0 as *const xmlChar;
}
#[c2rust::src_loc = "8700:1"]
unsafe extern "C" fn xmlParseQName(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *mut *const xmlChar,
) -> *const xmlChar {
    let mut l: *const xmlChar = 0 as *const xmlChar;
    let mut p: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    l = xmlParseNCName(ctxt);
    if l.is_null() {
        if *(*(*ctxt).input).cur as std::ffi::c_int == ':' as i32 {
            l = xmlParseName(ctxt);
            if !l.is_null() {
                xmlNsErr(
                    ctxt,
                    XML_NS_ERR_QNAME,
                    b"Failed to parse QName '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    l,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
                *prefix = 0 as *const xmlChar;
                return l;
            }
        }
        return 0 as *const xmlChar;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == ':' as i32 {
        xmlNextChar(ctxt);
        p = l;
        l = xmlParseNCName(ctxt);
        if l.is_null() {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return 0 as *const xmlChar;
            }
            xmlNsErr(
                ctxt,
                XML_NS_ERR_QNAME,
                b"Failed to parse QName '%s:'\n\0" as *const u8 as *const std::ffi::c_char,
                p,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
            l = xmlParseNmtoken(ctxt);
            if l.is_null() {
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *const xmlChar;
                }
                tmp = xmlBuildQName(
                    b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    p,
                    0 as *mut xmlChar,
                    0 as std::ffi::c_int,
                );
            } else {
                tmp = xmlBuildQName(l, p, 0 as *mut xmlChar, 0 as std::ffi::c_int);
                xmlFree.expect("non-null function pointer")(
                    l as *mut std::ffi::c_char as *mut std::ffi::c_void,
                );
            }
            p = xmlDictLookup((*ctxt).dict, tmp, -(1 as std::ffi::c_int));
            if !tmp.is_null() {
                xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            }
            *prefix = 0 as *const xmlChar;
            return p;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ':' as i32 {
            let mut tmp_0: *mut xmlChar = 0 as *mut xmlChar;
            xmlNsErr(
                ctxt,
                XML_NS_ERR_QNAME,
                b"Failed to parse QName '%s:%s:'\n\0" as *const u8 as *const std::ffi::c_char,
                p,
                l,
                0 as *const xmlChar,
            );
            xmlNextChar(ctxt);
            tmp_0 = xmlParseName(ctxt) as *mut xmlChar;
            if !tmp_0.is_null() {
                tmp_0 = xmlBuildQName(tmp_0, l, 0 as *mut xmlChar, 0 as std::ffi::c_int);
                l = xmlDictLookup((*ctxt).dict, tmp_0, -(1 as std::ffi::c_int));
                if !tmp_0.is_null() {
                    xmlFree.expect("non-null function pointer")(tmp_0 as *mut std::ffi::c_void);
                }
                *prefix = p;
                return l;
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return 0 as *const xmlChar;
            }
            tmp_0 = xmlBuildQName(
                b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                l,
                0 as *mut xmlChar,
                0 as std::ffi::c_int,
            );
            l = xmlDictLookup((*ctxt).dict, tmp_0, -(1 as std::ffi::c_int));
            if !tmp_0.is_null() {
                xmlFree.expect("non-null function pointer")(tmp_0 as *mut std::ffi::c_void);
            }
            *prefix = p;
            return l;
        }
        *prefix = p;
    } else {
        *prefix = 0 as *const xmlChar;
    }
    return l;
}
#[c2rust::src_loc = "8785:1"]
unsafe extern "C" fn xmlParseQNameAndCompare(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
) -> *const xmlChar {
    let mut cmp: *const xmlChar = 0 as *const xmlChar;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut prefix2: *const xmlChar = 0 as *const xmlChar;
    if prefix.is_null() {
        return xmlParseNameAndCompare(ctxt, name);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    in_0 = (*(*ctxt).input).cur;
    cmp = prefix;
    while *in_0 as std::ffi::c_int != 0 as std::ffi::c_int
        && *in_0 as std::ffi::c_int == *cmp as std::ffi::c_int
    {
        in_0 = in_0.offset(1);
        in_0;
        cmp = cmp.offset(1);
        cmp;
    }
    if *cmp as std::ffi::c_int == 0 as std::ffi::c_int && *in_0 as std::ffi::c_int == ':' as i32 {
        in_0 = in_0.offset(1);
        in_0;
        cmp = name;
        while *in_0 as std::ffi::c_int != 0 as std::ffi::c_int
            && *in_0 as std::ffi::c_int == *cmp as std::ffi::c_int
        {
            in_0 = in_0.offset(1);
            in_0;
            cmp = cmp.offset(1);
            cmp;
        }
        if *cmp as std::ffi::c_int == 0 as std::ffi::c_int
            && (*in_0 as std::ffi::c_int == '>' as i32
                || (*in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *in_0 as std::ffi::c_int
                        && *in_0 as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int))
        {
            (*(*ctxt).input).cur = in_0;
            return 1 as std::ffi::c_int as *const xmlChar;
        }
    }
    ret = xmlParseQName(ctxt, &mut prefix2);
    if ret == name && prefix == prefix2 {
        return 1 as std::ffi::c_int as *const xmlChar;
    }
    return ret;
}
#[c2rust::src_loc = "8871:1"]
unsafe extern "C" fn xmlParseAttValueInternal(
    mut ctxt: xmlParserCtxtPtr,
    mut len: *mut std::ffi::c_int,
    mut alloc: *mut std::ffi::c_int,
    mut normalize: std::ffi::c_int,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut limit: xmlChar = 0 as xmlChar;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut start: *const xmlChar = 0 as *const xmlChar;
    let mut end: *const xmlChar = 0 as *const xmlChar;
    let mut last: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut line: std::ffi::c_int = 0;
    let mut col: std::ffi::c_int = 0;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    in_0 = (*(*ctxt).input).cur as *mut xmlChar;
    line = (*(*ctxt).input).line;
    col = (*(*ctxt).input).col;
    if *in_0 as std::ffi::c_int != '"' as i32 && *in_0 as std::ffi::c_int != '\'' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_ATTRIBUTE_NOT_STARTED,
            0 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    (*ctxt).instate = XML_PARSER_ATTRIBUTE_VALUE;
    let fresh98 = in_0;
    in_0 = in_0.offset(1);
    limit = *fresh98;
    col += 1;
    col;
    end = (*(*ctxt).input).end;
    start = in_0;
    if in_0 >= end {
        let mut oldbase: *const xmlChar = (*(*ctxt).input).base;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            return 0 as *mut xmlChar;
        }
        if oldbase != (*(*ctxt).input).base {
            let mut delta: ptrdiff_t = ((*(*ctxt).input).base).offset_from(oldbase) as ptrdiff_t;
            start = start.offset(delta as isize);
            in_0 = in_0.offset(delta as isize);
        }
        end = (*(*ctxt).input).end;
    }
    if normalize != 0 {
        while in_0 < end
            && *in_0 as std::ffi::c_int != limit as std::ffi::c_int
            && (*in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0x9 as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                line += 1;
                line;
                col = 1 as std::ffi::c_int;
            } else {
                col += 1;
                col;
            }
            in_0 = in_0.offset(1);
            in_0;
            start = in_0;
            if in_0 >= end {
                let mut oldbase_0: *const xmlChar = (*(*ctxt).input).base;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *mut xmlChar;
                }
                if oldbase_0 != (*(*ctxt).input).base {
                    let mut delta_0: ptrdiff_t =
                        ((*(*ctxt).input).base).offset_from(oldbase_0) as ptrdiff_t;
                    start = start.offset(delta_0 as isize);
                    in_0 = in_0.offset(delta_0 as isize);
                }
                end = (*(*ctxt).input).end;
                if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ATTRIBUTE_NOT_FINISHED,
                        b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *mut xmlChar;
                }
            }
        }
        while in_0 < end
            && *in_0 as std::ffi::c_int != limit as std::ffi::c_int
            && *in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7f as std::ffi::c_int
            && *in_0 as std::ffi::c_int != '&' as i32
            && *in_0 as std::ffi::c_int != '<' as i32
        {
            col += 1;
            col;
            let fresh99 = in_0;
            in_0 = in_0.offset(1);
            if *fresh99 as std::ffi::c_int == 0x20 as std::ffi::c_int
                && *in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
            {
                break;
            }
            if in_0 >= end {
                let mut oldbase_1: *const xmlChar = (*(*ctxt).input).base;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *mut xmlChar;
                }
                if oldbase_1 != (*(*ctxt).input).base {
                    let mut delta_1: ptrdiff_t =
                        ((*(*ctxt).input).base).offset_from(oldbase_1) as ptrdiff_t;
                    start = start.offset(delta_1 as isize);
                    in_0 = in_0.offset(delta_1 as isize);
                }
                end = (*(*ctxt).input).end;
                if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ATTRIBUTE_NOT_FINISHED,
                        b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *mut xmlChar;
                }
            }
        }
        last = in_0;
        while *last.offset(-(1 as std::ffi::c_int) as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            && last > start
        {
            last = last.offset(-1);
            last;
        }
        while in_0 < end
            && *in_0 as std::ffi::c_int != limit as std::ffi::c_int
            && (*in_0 as std::ffi::c_int == 0x20 as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0x9 as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int
                || *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            if *in_0 as std::ffi::c_int == 0xa as std::ffi::c_int {
                line += 1;
                line;
                col = 1 as std::ffi::c_int;
            } else {
                col += 1;
                col;
            }
            in_0 = in_0.offset(1);
            in_0;
            if in_0 >= end {
                let mut oldbase_2: *const xmlChar = (*(*ctxt).input).base;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *mut xmlChar;
                }
                if oldbase_2 != (*(*ctxt).input).base {
                    let mut delta_2: ptrdiff_t =
                        ((*(*ctxt).input).base).offset_from(oldbase_2) as ptrdiff_t;
                    start = start.offset(delta_2 as isize);
                    in_0 = in_0.offset(delta_2 as isize);
                    last = last.offset(delta_2 as isize);
                }
                end = (*(*ctxt).input).end;
                if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ATTRIBUTE_NOT_FINISHED,
                        b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *mut xmlChar;
                }
            }
        }
        if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
            && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_ATTRIBUTE_NOT_FINISHED,
                b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as *mut xmlChar;
        }
        if *in_0 as std::ffi::c_int != limit as std::ffi::c_int {
            current_block = 5841505649604426607;
        } else {
            current_block = 6950488995570599823;
        }
    } else {
        while in_0 < end
            && *in_0 as std::ffi::c_int != limit as std::ffi::c_int
            && *in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7f as std::ffi::c_int
            && *in_0 as std::ffi::c_int != '&' as i32
            && *in_0 as std::ffi::c_int != '<' as i32
        {
            in_0 = in_0.offset(1);
            in_0;
            col += 1;
            col;
            if in_0 >= end {
                let mut oldbase_3: *const xmlChar = (*(*ctxt).input).base;
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                    return 0 as *mut xmlChar;
                }
                if oldbase_3 != (*(*ctxt).input).base {
                    let mut delta_3: ptrdiff_t =
                        ((*(*ctxt).input).base).offset_from(oldbase_3) as ptrdiff_t;
                    start = start.offset(delta_3 as isize);
                    in_0 = in_0.offset(delta_3 as isize);
                }
                end = (*(*ctxt).input).end;
                if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
                    && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
                {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_ATTRIBUTE_NOT_FINISHED,
                        b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *mut xmlChar;
                }
            }
        }
        last = in_0;
        if in_0.offset_from(start) as std::ffi::c_long > 10000000 as std::ffi::c_long
            && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_ATTRIBUTE_NOT_FINISHED,
                b"AttValue length too long\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as *mut xmlChar;
        }
        if *in_0 as std::ffi::c_int != limit as std::ffi::c_int {
            current_block = 5841505649604426607;
        } else {
            current_block = 6950488995570599823;
        }
    }
    match current_block {
        5841505649604426607 => {
            if !alloc.is_null() {
                *alloc = 1 as std::ffi::c_int;
            }
            return xmlParseAttValueComplex(ctxt, len, normalize);
        }
        _ => {
            in_0 = in_0.offset(1);
            in_0;
            col += 1;
            col;
            if !len.is_null() {
                *len = last.offset_from(start) as std::ffi::c_long as std::ffi::c_int;
                ret = start as *mut xmlChar;
            } else {
                if !alloc.is_null() {
                    *alloc = 1 as std::ffi::c_int;
                }
                ret = xmlStrndup(
                    start,
                    last.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            (*(*ctxt).input).cur = in_0;
            (*(*ctxt).input).line = line;
            (*(*ctxt).input).col = col;
            if !alloc.is_null() {
                *alloc = 0 as std::ffi::c_int;
            }
            return ret;
        }
    };
}
#[c2rust::src_loc = "9039:1"]
unsafe extern "C" fn xmlParseAttribute2(
    mut ctxt: xmlParserCtxtPtr,
    mut pref: *const xmlChar,
    mut elem: *const xmlChar,
    mut prefix: *mut *const xmlChar,
    mut value: *mut *mut xmlChar,
    mut len: *mut std::ffi::c_int,
    mut alloc: *mut std::ffi::c_int,
) -> *const xmlChar {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut internal_val: *mut xmlChar = 0 as *mut xmlChar;
    let mut normalize: std::ffi::c_int = 0 as std::ffi::c_int;
    *value = 0 as *mut xmlChar;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    name = xmlParseQName(ctxt, prefix);
    if name.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"error parsing attribute name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    if !((*ctxt).attsSpecial).is_null() {
        let mut type_0: std::ffi::c_int = 0;
        type_0 = xmlHashQLookup2((*ctxt).attsSpecial, pref, elem, *prefix, name) as ptrdiff_t
            as std::ffi::c_int;
        if type_0 != 0 as std::ffi::c_int {
            normalize = 1 as std::ffi::c_int;
        }
    }
    xmlSkipBlankChars(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '=' as i32 {
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        val = xmlParseAttValueInternal(ctxt, len, alloc, normalize);
        if normalize != 0 {
            if *alloc != 0 {
                let mut val2: *const xmlChar = 0 as *const xmlChar;
                val2 = xmlAttrNormalizeSpace2(ctxt, val, len);
                if !val2.is_null() && val2 != val as *const xmlChar {
                    xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
                    val = val2 as *mut xmlChar;
                }
            }
        }
        (*ctxt).instate = XML_PARSER_CONTENT;
    } else {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_ATTRIBUTE_WITHOUT_VALUE,
            b"Specification mandates value for attribute %s\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
        );
        return 0 as *const xmlChar;
    }
    if *prefix == (*ctxt).str_xml {
        if (*ctxt).pedantic != 0
            && xmlStrEqual(
                name,
                b"lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            internal_val = xmlStrndup(val, *len);
            if xmlCheckLanguageID(internal_val) == 0 {
                xmlWarningMsg(
                    ctxt,
                    XML_WAR_LANG_VALUE,
                    b"Malformed value for xml:lang : %s\n\0" as *const u8
                        as *const std::ffi::c_char,
                    internal_val,
                    0 as *const xmlChar,
                );
            }
        }
        if xmlStrEqual(
            name,
            b"space\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            internal_val = xmlStrndup(val, *len);
            if xmlStrEqual(
                internal_val,
                b"default\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                *(*ctxt).space = 0 as std::ffi::c_int;
            } else if xmlStrEqual(
                internal_val,
                b"preserve\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                *(*ctxt).space = 1 as std::ffi::c_int;
            } else {
                xmlWarningMsg(
                    ctxt,
                    XML_WAR_SPACE_VALUE,
                    b"Invalid value \"%s\" for xml:space : \"default\" or \"preserve\" expected\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    internal_val,
                    0 as *const xmlChar,
                );
            }
        }
        if !internal_val.is_null() {
            xmlFree.expect("non-null function pointer")(internal_val as *mut std::ffi::c_void);
        }
    }
    *value = val;
    return name;
}
#[c2rust::src_loc = "9170:1"]
unsafe extern "C" fn xmlParseStartTag2(
    mut ctxt: xmlParserCtxtPtr,
    mut pref: *mut *const xmlChar,
    mut URI: *mut *const xmlChar,
    mut tlen: *mut std::ffi::c_int,
) -> *const xmlChar {
    let mut current_block: u64;
    let mut localname: *const xmlChar = 0 as *const xmlChar;
    let mut prefix: *const xmlChar = 0 as *const xmlChar;
    let mut attname: *const xmlChar = 0 as *const xmlChar;
    let mut aprefix: *const xmlChar = 0 as *const xmlChar;
    let mut nsname: *const xmlChar = 0 as *const xmlChar;
    let mut attvalue: *mut xmlChar = 0 as *mut xmlChar;
    let mut atts: *mut *const xmlChar = (*ctxt).atts;
    let mut maxatts: std::ffi::c_int = (*ctxt).maxatts;
    let mut nratts: std::ffi::c_int = 0;
    let mut nbatts: std::ffi::c_int = 0;
    let mut nbdef: std::ffi::c_int = 0;
    let mut inputid: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut nbNs: std::ffi::c_int = 0;
    let mut attval: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_ulong = 0;
    let mut nsNr: std::ffi::c_int = (*ctxt).nsNr;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32 {
        return 0 as *const xmlChar;
    }
    (*(*ctxt).input).col += 1;
    (*(*ctxt).input).col;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
    (*(*ctxt).input).cur;
    (*ctxt).nbChars += 1;
    (*ctxt).nbChars;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
    }
    cur = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
        as std::ffi::c_ulong;
    inputid = (*(*ctxt).input).id;
    nbatts = 0 as std::ffi::c_int;
    nratts = 0 as std::ffi::c_int;
    nbdef = 0 as std::ffi::c_int;
    nbNs = 0 as std::ffi::c_int;
    attval = 0 as std::ffi::c_int;
    (*ctxt).nsNr = nsNr;
    localname = xmlParseQName(ctxt, &mut prefix);
    if localname.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NAME_REQUIRED,
            b"StartTag: invalid element name\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *const xmlChar;
    }
    *tlen = (((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
        as std::ffi::c_ulong)
        .wrapping_sub(cur) as std::ffi::c_int;
    xmlSkipBlankChars(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    loop {
        if !(*(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
            && (*(*(*ctxt).input).cur as std::ffi::c_int != '/' as i32
                || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                    as std::ffi::c_int
                    != '>' as i32)
            && (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int)
        {
            current_block = 14953815020842398287;
            break;
        }
        let mut q: *const xmlChar = (*(*ctxt).input).cur;
        let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
        let mut len: std::ffi::c_int = -(1 as std::ffi::c_int);
        let mut alloc: std::ffi::c_int = 0 as std::ffi::c_int;
        attname = xmlParseAttribute2(
            ctxt,
            prefix,
            localname,
            &mut aprefix,
            &mut attvalue,
            &mut len,
            &mut alloc,
        );
        if !(attname.is_null() || attvalue.is_null()) {
            if len < 0 as std::ffi::c_int {
                len = xmlStrlen(attvalue);
            }
            if attname == (*ctxt).str_xmlns && aprefix.is_null() {
                let mut URL: *const xmlChar = xmlDictLookup((*ctxt).dict, attvalue, len);
                let mut uri: xmlURIPtr = 0 as *mut xmlURI;
                if URL.is_null() {
                    xmlErrMemory(
                        ctxt,
                        b"dictionary allocation failure\0" as *const u8 as *const std::ffi::c_char,
                    );
                    if !attvalue.is_null() && alloc != 0 as std::ffi::c_int {
                        xmlFree.expect("non-null function pointer")(
                            attvalue as *mut std::ffi::c_void,
                        );
                    }
                    localname = 0 as *const xmlChar;
                    current_block = 7095277056481772049;
                    break;
                } else {
                    if *URL as std::ffi::c_int != 0 as std::ffi::c_int {
                        uri = xmlParseURI(URL as *const std::ffi::c_char);
                        if uri.is_null() {
                            xmlNsErr(
                                ctxt,
                                XML_WAR_NS_URI,
                                b"xmlns: '%s' is not a valid URI\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                URL,
                                0 as *const xmlChar,
                                0 as *const xmlChar,
                            );
                        } else {
                            if ((*uri).scheme).is_null() {
                                xmlNsWarn(
                                    ctxt,
                                    XML_WAR_NS_URI_RELATIVE,
                                    b"xmlns: URI %s is not absolute\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    URL,
                                    0 as *const xmlChar,
                                    0 as *const xmlChar,
                                );
                            }
                            xmlFreeURI(uri);
                        }
                        if URL == (*ctxt).str_xml_ns {
                            if attname != (*ctxt).str_xml {
                                xmlNsErr(
                                    ctxt,
                                    XML_NS_ERR_XML_NAMESPACE,
                                    b"xml namespace URI cannot be the default namespace\n\0"
                                        as *const u8
                                        as *const std::ffi::c_char,
                                    0 as *const xmlChar,
                                    0 as *const xmlChar,
                                    0 as *const xmlChar,
                                );
                            }
                            current_block = 12241442573767923772;
                        } else if len == 29 as std::ffi::c_int
                            && xmlStrEqual(
                                URL,
                                b"http://www.w3.org/2000/xmlns/\0" as *const u8
                                    as *const std::ffi::c_char
                                    as *mut xmlChar,
                            ) != 0
                        {
                            xmlNsErr(
                                ctxt,
                                XML_NS_ERR_XML_NAMESPACE,
                                b"reuse of the xmlns namespace name is forbidden\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                0 as *const xmlChar,
                                0 as *const xmlChar,
                                0 as *const xmlChar,
                            );
                            current_block = 12241442573767923772;
                        } else {
                            current_block = 13619784596304402172;
                        }
                    } else {
                        current_block = 13619784596304402172;
                    }
                    match current_block {
                        12241442573767923772 => {}
                        _ => {
                            j = 1 as std::ffi::c_int;
                            while j <= nbNs {
                                if (*((*ctxt).nsTab)
                                    .offset(((*ctxt).nsNr - 2 as std::ffi::c_int * j) as isize))
                                .is_null()
                                {
                                    break;
                                }
                                j += 1;
                                j;
                            }
                            if j <= nbNs {
                                xmlErrAttributeDup(ctxt, 0 as *const xmlChar, attname);
                            } else if nsPush(ctxt, 0 as *const xmlChar, URL) > 0 as std::ffi::c_int
                            {
                                nbNs += 1;
                                nbNs;
                            }
                        }
                    }
                }
            } else if aprefix == (*ctxt).str_xmlns {
                let mut URL_0: *const xmlChar = xmlDictLookup((*ctxt).dict, attvalue, len);
                let mut uri_0: xmlURIPtr = 0 as *mut xmlURI;
                if attname == (*ctxt).str_xml {
                    if URL_0 != (*ctxt).str_xml_ns {
                        xmlNsErr(
                            ctxt,
                            XML_NS_ERR_XML_NAMESPACE,
                            b"xml namespace prefix mapped to wrong URI\n\0" as *const u8
                                as *const std::ffi::c_char,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                        );
                    }
                } else if URL_0 == (*ctxt).str_xml_ns {
                    if attname != (*ctxt).str_xml {
                        xmlNsErr(
                            ctxt,
                            XML_NS_ERR_XML_NAMESPACE,
                            b"xml namespace URI mapped to wrong prefix\n\0" as *const u8
                                as *const std::ffi::c_char,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                        );
                    }
                } else if attname == (*ctxt).str_xmlns {
                    xmlNsErr(
                        ctxt,
                        XML_NS_ERR_XML_NAMESPACE,
                        b"redefinition of the xmlns prefix is forbidden\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                } else if len == 29 as std::ffi::c_int
                    && xmlStrEqual(
                        URL_0,
                        b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const std::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                {
                    xmlNsErr(
                        ctxt,
                        XML_NS_ERR_XML_NAMESPACE,
                        b"reuse of the xmlns namespace name is forbidden\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                } else if URL_0.is_null()
                    || *URL_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                {
                    xmlNsErr(
                        ctxt,
                        XML_NS_ERR_XML_NAMESPACE,
                        b"xmlns:%s: Empty XML namespace is not allowed\n\0" as *const u8
                            as *const std::ffi::c_char,
                        attname,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                } else {
                    uri_0 = xmlParseURI(URL_0 as *const std::ffi::c_char);
                    if uri_0.is_null() {
                        xmlNsErr(
                            ctxt,
                            XML_WAR_NS_URI,
                            b"xmlns:%s: '%s' is not a valid URI\n\0" as *const u8
                                as *const std::ffi::c_char,
                            attname,
                            URL_0,
                            0 as *const xmlChar,
                        );
                    } else {
                        if (*ctxt).pedantic != 0 && ((*uri_0).scheme).is_null() {
                            xmlNsWarn(
                                ctxt,
                                XML_WAR_NS_URI_RELATIVE,
                                b"xmlns:%s: URI %s is not absolute\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                attname,
                                URL_0,
                                0 as *const xmlChar,
                            );
                        }
                        xmlFreeURI(uri_0);
                    }
                    j = 1 as std::ffi::c_int;
                    while j <= nbNs {
                        if *((*ctxt).nsTab)
                            .offset(((*ctxt).nsNr - 2 as std::ffi::c_int * j) as isize)
                            == attname
                        {
                            break;
                        }
                        j += 1;
                        j;
                    }
                    if j <= nbNs {
                        xmlErrAttributeDup(ctxt, aprefix, attname);
                    } else if nsPush(ctxt, attname, URL_0) > 0 as std::ffi::c_int {
                        nbNs += 1;
                        nbNs;
                    }
                }
            } else {
                if atts.is_null() || nbatts + 5 as std::ffi::c_int > maxatts {
                    if xmlCtxtGrowAttrs(ctxt, nbatts + 5 as std::ffi::c_int) < 0 as std::ffi::c_int
                    {
                        current_block = 12241442573767923772;
                    } else {
                        maxatts = (*ctxt).maxatts;
                        atts = (*ctxt).atts;
                        current_block = 4928646496496689183;
                    }
                } else {
                    current_block = 4928646496496689183;
                }
                match current_block {
                    12241442573767923772 => {}
                    _ => {
                        let fresh100 = nratts;
                        nratts = nratts + 1;
                        *((*ctxt).attallocs).offset(fresh100 as isize) = alloc;
                        let fresh101 = nbatts;
                        nbatts = nbatts + 1;
                        let ref mut fresh102 = *atts.offset(fresh101 as isize);
                        *fresh102 = attname;
                        let fresh103 = nbatts;
                        nbatts = nbatts + 1;
                        let ref mut fresh104 = *atts.offset(fresh103 as isize);
                        *fresh104 = aprefix;
                        if alloc != 0 {
                            let fresh105 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh106 = *atts.offset(fresh105 as isize);
                            *fresh106 = 0 as *const xmlChar;
                        } else {
                            let fresh107 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh108 = *atts.offset(fresh107 as isize);
                            *fresh108 = (*(*ctxt).input).base;
                        }
                        let fresh109 = nbatts;
                        nbatts = nbatts + 1;
                        let ref mut fresh110 = *atts.offset(fresh109 as isize);
                        *fresh110 = attvalue;
                        attvalue = attvalue.offset(len as isize);
                        let fresh111 = nbatts;
                        nbatts = nbatts + 1;
                        let ref mut fresh112 = *atts.offset(fresh111 as isize);
                        *fresh112 = attvalue;
                        if alloc != 0 as std::ffi::c_int {
                            attval = 1 as std::ffi::c_int;
                        }
                        attvalue = 0 as *mut xmlChar;
                    }
                }
            }
        }
        if !attvalue.is_null() && alloc != 0 as std::ffi::c_int {
            xmlFree.expect("non-null function pointer")(attvalue as *mut std::ffi::c_void);
            attvalue = 0 as *mut xmlChar;
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            current_block = 14953815020842398287;
            break;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '>' as i32
        {
            current_block = 14953815020842398287;
            break;
        }
        if xmlSkipBlankChars(ctxt) == 0 as std::ffi::c_int {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_SPACE_REQUIRED,
                b"attributes construct error\n\0" as *const u8 as *const std::ffi::c_char,
            );
            current_block = 14953815020842398287;
            break;
        } else if cons as std::ffi::c_ulong == (*(*ctxt).input).consumed
            && q == (*(*ctxt).input).cur
            && attname.is_null()
            && attvalue.is_null()
        {
            xmlFatalErr(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"xmlParseStartTag: problem parsing attributes\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            current_block = 14953815020842398287;
            break;
        } else if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
    }
    match current_block {
        14953815020842398287 => {
            if (*(*ctxt).input).id != inputid {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_INTERNAL_ERROR,
                    b"Unexpected change of input\n\0" as *const u8 as *const std::ffi::c_char,
                );
                localname = 0 as *const xmlChar;
            } else {
                i = 0 as std::ffi::c_int;
                j = 0 as std::ffi::c_int;
                while j < nratts {
                    if !(*atts.offset((i + 2 as std::ffi::c_int) as isize)).is_null() {
                        let mut offset: ptrdiff_t = ((*(*ctxt).input).base)
                            .offset_from(*atts.offset((i + 2 as std::ffi::c_int) as isize))
                            as ptrdiff_t;
                        let ref mut fresh113 = *atts.offset((i + 2 as std::ffi::c_int) as isize);
                        *fresh113 = 0 as *const xmlChar;
                        let ref mut fresh114 = *atts.offset((i + 3 as std::ffi::c_int) as isize);
                        *fresh114 = (*fresh114).offset(offset as isize);
                        let ref mut fresh115 = *atts.offset((i + 4 as std::ffi::c_int) as isize);
                        *fresh115 = (*fresh115).offset(offset as isize);
                    }
                    i += 5 as std::ffi::c_int;
                    j += 1;
                    j;
                }
                if !((*ctxt).attsDefault).is_null() {
                    let mut defaults: xmlDefAttrsPtr = 0 as *mut xmlDefAttrs;
                    defaults =
                        xmlHashLookup2((*ctxt).attsDefault, localname, prefix) as xmlDefAttrsPtr;
                    if !defaults.is_null() {
                        i = 0 as std::ffi::c_int;
                        loop {
                            if !(i < (*defaults).nbAttrs) {
                                current_block = 6644752249785531703;
                                break;
                            }
                            attname = *((*defaults).values)
                                .as_mut_ptr()
                                .offset((5 as std::ffi::c_int * i) as isize);
                            aprefix = *((*defaults).values)
                                .as_mut_ptr()
                                .offset((5 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize);
                            if attname == (*ctxt).str_xmlns && aprefix.is_null() {
                                j = 1 as std::ffi::c_int;
                                while j <= nbNs {
                                    if (*((*ctxt).nsTab)
                                        .offset(((*ctxt).nsNr - 2 as std::ffi::c_int * j) as isize))
                                    .is_null()
                                    {
                                        break;
                                    }
                                    j += 1;
                                    j;
                                }
                                if !(j <= nbNs) {
                                    nsname = xmlGetNamespace(ctxt, 0 as *const xmlChar);
                                    if nsname
                                        != *((*defaults).values).as_mut_ptr().offset(
                                            (5 as std::ffi::c_int * i + 2 as std::ffi::c_int)
                                                as isize,
                                        )
                                    {
                                        if nsPush(
                                            ctxt,
                                            0 as *const xmlChar,
                                            *((*defaults).values).as_mut_ptr().offset(
                                                (5 as std::ffi::c_int * i + 2 as std::ffi::c_int)
                                                    as isize,
                                            ),
                                        ) > 0 as std::ffi::c_int
                                        {
                                            nbNs += 1;
                                            nbNs;
                                        }
                                    }
                                }
                            } else if aprefix == (*ctxt).str_xmlns {
                                j = 1 as std::ffi::c_int;
                                while j <= nbNs {
                                    if *((*ctxt).nsTab)
                                        .offset(((*ctxt).nsNr - 2 as std::ffi::c_int * j) as isize)
                                        == attname
                                    {
                                        break;
                                    }
                                    j += 1;
                                    j;
                                }
                                if !(j <= nbNs) {
                                    nsname = xmlGetNamespace(ctxt, attname);
                                    if nsname
                                        != *((*defaults).values)
                                            .as_mut_ptr()
                                            .offset(2 as std::ffi::c_int as isize)
                                    {
                                        if nsPush(
                                            ctxt,
                                            attname,
                                            *((*defaults).values).as_mut_ptr().offset(
                                                (5 as std::ffi::c_int * i + 2 as std::ffi::c_int)
                                                    as isize,
                                            ),
                                        ) > 0 as std::ffi::c_int
                                        {
                                            nbNs += 1;
                                            nbNs;
                                        }
                                    }
                                }
                            } else {
                                j = 0 as std::ffi::c_int;
                                while j < nbatts {
                                    if attname == *atts.offset(j as isize)
                                        && aprefix
                                            == *atts.offset((j + 1 as std::ffi::c_int) as isize)
                                    {
                                        break;
                                    }
                                    j += 5 as std::ffi::c_int;
                                }
                                if !(j < nbatts) {
                                    if atts.is_null() || nbatts + 5 as std::ffi::c_int > maxatts {
                                        if xmlCtxtGrowAttrs(ctxt, nbatts + 5 as std::ffi::c_int)
                                            < 0 as std::ffi::c_int
                                        {
                                            localname = 0 as *const xmlChar;
                                            current_block = 7095277056481772049;
                                            break;
                                        } else {
                                            maxatts = (*ctxt).maxatts;
                                            atts = (*ctxt).atts;
                                        }
                                    }
                                    let fresh116 = nbatts;
                                    nbatts = nbatts + 1;
                                    let ref mut fresh117 = *atts.offset(fresh116 as isize);
                                    *fresh117 = attname;
                                    let fresh118 = nbatts;
                                    nbatts = nbatts + 1;
                                    let ref mut fresh119 = *atts.offset(fresh118 as isize);
                                    *fresh119 = aprefix;
                                    if aprefix.is_null() {
                                        let fresh120 = nbatts;
                                        nbatts = nbatts + 1;
                                        let ref mut fresh121 = *atts.offset(fresh120 as isize);
                                        *fresh121 = 0 as *const xmlChar;
                                    } else {
                                        let fresh122 = nbatts;
                                        nbatts = nbatts + 1;
                                        let ref mut fresh123 = *atts.offset(fresh122 as isize);
                                        *fresh123 = xmlGetNamespace(ctxt, aprefix);
                                    }
                                    let fresh124 = nbatts;
                                    nbatts = nbatts + 1;
                                    let ref mut fresh125 = *atts.offset(fresh124 as isize);
                                    *fresh125 = *((*defaults).values).as_mut_ptr().offset(
                                        (5 as std::ffi::c_int * i + 2 as std::ffi::c_int) as isize,
                                    );
                                    let fresh126 = nbatts;
                                    nbatts = nbatts + 1;
                                    let ref mut fresh127 = *atts.offset(fresh126 as isize);
                                    *fresh127 = *((*defaults).values).as_mut_ptr().offset(
                                        (5 as std::ffi::c_int * i + 3 as std::ffi::c_int) as isize,
                                    );
                                    if (*ctxt).standalone == 1 as std::ffi::c_int
                                        && !(*((*defaults).values).as_mut_ptr().offset(
                                            (5 as std::ffi::c_int * i + 4 as std::ffi::c_int)
                                                as isize,
                                        ))
                                        .is_null()
                                    {
                                        xmlValidityError(
                                            ctxt,
                                            XML_DTD_STANDALONE_DEFAULTED,
                                            b"standalone: attribute %s on %s defaulted from external subset\n\0"
                                                as *const u8 as *const std::ffi::c_char,
                                            attname,
                                            localname,
                                        );
                                    }
                                    nbdef += 1;
                                    nbdef;
                                }
                            }
                            i += 1;
                            i;
                        }
                    } else {
                        current_block = 6644752249785531703;
                    }
                } else {
                    current_block = 6644752249785531703;
                }
                match current_block {
                    7095277056481772049 => {}
                    _ => {
                        i = 0 as std::ffi::c_int;
                        while i < nbatts {
                            if !(*atts.offset((i + 1 as std::ffi::c_int) as isize)).is_null() {
                                nsname = xmlGetNamespace(
                                    ctxt,
                                    *atts.offset((i + 1 as std::ffi::c_int) as isize),
                                );
                                if nsname.is_null() {
                                    xmlNsErr(
                                        ctxt,
                                        XML_NS_ERR_UNDEFINED_NAMESPACE,
                                        b"Namespace prefix %s for %s on %s is not defined\n\0"
                                            as *const u8
                                            as *const std::ffi::c_char,
                                        *atts.offset((i + 1 as std::ffi::c_int) as isize),
                                        *atts.offset(i as isize),
                                        localname,
                                    );
                                }
                                let ref mut fresh128 =
                                    *atts.offset((i + 2 as std::ffi::c_int) as isize);
                                *fresh128 = nsname;
                            } else {
                                nsname = 0 as *const xmlChar;
                            }
                            j = 0 as std::ffi::c_int;
                            while j < i {
                                if *atts.offset(i as isize) == *atts.offset(j as isize) {
                                    if *atts.offset((i + 1 as std::ffi::c_int) as isize)
                                        == *atts.offset((j + 1 as std::ffi::c_int) as isize)
                                    {
                                        xmlErrAttributeDup(
                                            ctxt,
                                            *atts.offset((i + 1 as std::ffi::c_int) as isize),
                                            *atts.offset(i as isize),
                                        );
                                        break;
                                    } else if !nsname.is_null()
                                        && *atts.offset((j + 2 as std::ffi::c_int) as isize)
                                            == nsname
                                    {
                                        xmlNsErr(
                                            ctxt,
                                            XML_NS_ERR_ATTRIBUTE_REDEFINED,
                                            b"Namespaced Attribute %s in '%s' redefined\n\0"
                                                as *const u8
                                                as *const std::ffi::c_char,
                                            *atts.offset(i as isize),
                                            nsname,
                                            0 as *const xmlChar,
                                        );
                                        break;
                                    }
                                }
                                j += 5 as std::ffi::c_int;
                            }
                            i += 5 as std::ffi::c_int;
                        }
                        nsname = xmlGetNamespace(ctxt, prefix);
                        if !prefix.is_null() && nsname.is_null() {
                            xmlNsErr(
                                ctxt,
                                XML_NS_ERR_UNDEFINED_NAMESPACE,
                                b"Namespace prefix %s on %s is not defined\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                prefix,
                                localname,
                                0 as *const xmlChar,
                            );
                        }
                        *pref = prefix;
                        *URI = nsname;
                        if !((*ctxt).sax).is_null()
                            && ((*(*ctxt).sax).startElementNs).is_some()
                            && (*ctxt).disableSAX == 0
                        {
                            if nbNs > 0 as std::ffi::c_int {
                                ((*(*ctxt).sax).startElementNs).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    localname,
                                    prefix,
                                    nsname,
                                    nbNs,
                                    &mut *((*ctxt).nsTab).offset(
                                        ((*ctxt).nsNr - 2 as std::ffi::c_int * nbNs) as isize,
                                    ),
                                    nbatts / 5 as std::ffi::c_int,
                                    nbdef,
                                    atts,
                                );
                            } else {
                                ((*(*ctxt).sax).startElementNs).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    localname,
                                    prefix,
                                    nsname,
                                    0 as std::ffi::c_int,
                                    0 as *mut *const xmlChar,
                                    nbatts / 5 as std::ffi::c_int,
                                    nbdef,
                                    atts,
                                );
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if attval != 0 as std::ffi::c_int {
        i = 3 as std::ffi::c_int;
        j = 0 as std::ffi::c_int;
        while j < nratts {
            if *((*ctxt).attallocs).offset(j as isize) != 0 as std::ffi::c_int
                && !(*atts.offset(i as isize)).is_null()
            {
                xmlFree.expect("non-null function pointer")(
                    *atts.offset(i as isize) as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            i += 5 as std::ffi::c_int;
            j += 1;
            j;
        }
    }
    return localname;
}
#[c2rust::src_loc = "9611:1"]
unsafe extern "C" fn xmlParseEndTag2(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut line: std::ffi::c_int,
    mut nsNr: std::ffi::c_int,
    mut tlen: std::ffi::c_int,
) {
    let mut current_block: u64;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut curLength: size_t = 0;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
        || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != '/' as i32
    {
        xmlFatalErr(ctxt, XML_ERR_LTSLASH_REQUIRED, 0 as *const std::ffi::c_char);
        return;
    }
    (*ctxt).nbChars += 2 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 2 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    curLength =
        ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long as size_t;
    if tlen > 0 as std::ffi::c_int
        && curLength >= tlen as size_t
        && xmlStrncmp((*(*ctxt).input).cur, (*ctxt).name, tlen) == 0 as std::ffi::c_int
    {
        if curLength >= (tlen + 1 as std::ffi::c_int) as size_t
            && *((*(*ctxt).input).cur).offset(tlen as isize) as std::ffi::c_int == '>' as i32
        {
            (*(*ctxt).input).cur =
                ((*(*ctxt).input).cur).offset((tlen + 1 as std::ffi::c_int) as isize);
            (*(*ctxt).input).col += tlen + 1 as std::ffi::c_int;
            current_block = 776701694697697188;
        } else {
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(tlen as isize);
            (*(*ctxt).input).col += tlen;
            name = 1 as std::ffi::c_int as *mut xmlChar;
            current_block = 7175849428784450219;
        }
    } else {
        if prefix.is_null() {
            name = xmlParseNameAndCompare(ctxt, (*ctxt).name);
        } else {
            name = xmlParseQNameAndCompare(ctxt, (*ctxt).name, prefix);
        }
        current_block = 7175849428784450219;
    }
    match current_block {
        7175849428784450219 => {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return;
            }
            xmlSkipBlankChars(ctxt);
            if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
                || *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
            {
                xmlFatalErr(ctxt, XML_ERR_GT_REQUIRED, 0 as *const std::ffi::c_char);
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
                (*(*ctxt).input).cur;
                (*ctxt).nbChars += 1;
                (*ctxt).nbChars;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            }
            if name != 1 as std::ffi::c_int as *mut xmlChar as *const xmlChar {
                if name.is_null() {
                    name = b"unparseable\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
                }
                if line == 0 as std::ffi::c_int && !((*ctxt).node).is_null() {
                    line = (*(*ctxt).node).line as std::ffi::c_int;
                }
                xmlFatalErrMsgStrIntStr(
                    ctxt,
                    XML_ERR_TAG_NAME_MISMATCH,
                    b"Opening and ending tag mismatch: %s line %d and %s\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*ctxt).name,
                    line,
                    name,
                );
            }
        }
        _ => {}
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).endElementNs).is_some()
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).endElementNs).expect("non-null function pointer")(
            (*ctxt).userData,
            (*ctxt).name,
            prefix,
            URI,
        );
    }
    spacePop(ctxt);
    if nsNr != 0 as std::ffi::c_int {
        nsPop(ctxt, nsNr);
    }
}
#[no_mangle]
#[c2rust::src_loc = "9698:1"]
pub unsafe extern "C" fn xmlParseCDSect(mut ctxt: xmlParserCtxtPtr) {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 100 as std::ffi::c_int;
    let mut r: std::ffi::c_int = 0;
    let mut rl: std::ffi::c_int = 0;
    let mut s: std::ffi::c_int = 0;
    let mut sl: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '[' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'A' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '[' as i32
    {
        (*ctxt).nbChars += 9 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 9 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    } else {
        return;
    }
    (*ctxt).instate = XML_PARSER_CDATA_SECTION;
    r = xmlCurrentChar(ctxt, &mut rl);
    if if r < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= r && r <= 0xa as std::ffi::c_int
            || r == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= r) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= r && r <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= r && r <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= r && r <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } == 0
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_CDATA_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        (*ctxt).instate = XML_PARSER_CONTENT;
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
        (*(*ctxt).input).line += 1;
        (*(*ctxt).input).line;
        (*(*ctxt).input).col = 1 as std::ffi::c_int;
    } else {
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
    }
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(rl as isize);
    s = xmlCurrentChar(ctxt, &mut sl);
    if if s < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= s && s <= 0xa as std::ffi::c_int
            || s == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= s) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= s && s <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= s && s <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= s && s <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } == 0
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_CDATA_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        (*ctxt).instate = XML_PARSER_CONTENT;
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
        (*(*ctxt).input).line += 1;
        (*(*ctxt).input).line;
        (*(*ctxt).input).col = 1 as std::ffi::c_int;
    } else {
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
    }
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(sl as isize);
    cur = xmlCurrentChar(ctxt, &mut l);
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        return;
    }
    while (if cur < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
            || cur == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    }) != 0
        && (r != ']' as i32 || s != ']' as i32 || cur != '>' as i32)
    {
        if len + 5 as std::ffi::c_int >= size {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            if size > 10000000 as std::ffi::c_int
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_CDATA_NOT_FINISHED,
                    b"CData section too big found\0" as *const u8 as *const std::ffi::c_char,
                    0 as *const xmlChar,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return;
            }
            tmp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                ((size * 2 as std::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if tmp.is_null() {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return;
            }
            buf = tmp;
            size *= 2 as std::ffi::c_int;
        }
        if rl == 1 as std::ffi::c_int {
            let fresh129 = len;
            len = len + 1;
            *buf.offset(fresh129 as isize) = r as xmlChar;
        } else {
            len += xmlCopyCharMultiByte(&mut *buf.offset(len as isize), r);
        }
        r = s;
        rl = sl;
        s = cur;
        sl = l;
        count += 1;
        count;
        if count > 50 as std::ffi::c_int {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlGROW(ctxt);
            }
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return;
            }
            count = 0 as std::ffi::c_int;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        cur = xmlCurrentChar(ctxt, &mut l);
    }
    *buf.offset(len as isize) = 0 as xmlChar;
    (*ctxt).instate = XML_PARSER_CONTENT;
    if cur != '>' as i32 {
        xmlFatalErrMsgStr(
            ctxt,
            XML_ERR_CDATA_NOT_FINISHED,
            b"CData section not finished\n%.50s\n\0" as *const u8 as *const std::ffi::c_char,
            buf,
        );
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
        (*(*ctxt).input).line += 1;
        (*(*ctxt).input).line;
        (*(*ctxt).input).col = 1 as std::ffi::c_int;
    } else {
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
    }
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
    if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
        if ((*(*ctxt).sax).cdataBlock).is_some() {
            ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                (*ctxt).userData,
                buf,
                len,
            );
        } else if ((*(*ctxt).sax).characters).is_some() {
            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                (*ctxt).userData,
                buf,
                len,
            );
        }
    }
    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "9804:1"]
pub unsafe extern "C" fn xmlParseContent(mut ctxt: xmlParserCtxtPtr) {
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    while *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
        && (*(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
            || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                != '/' as i32)
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
    {
        let mut test: *const xmlChar = (*(*ctxt).input).cur;
        let mut cons: std::ffi::c_uint = (*(*ctxt).input).consumed as std::ffi::c_uint;
        let mut cur: *const xmlChar = (*(*ctxt).input).cur;
        if *cur as std::ffi::c_int == '<' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '?' as i32
        {
            xmlParsePI(ctxt);
        } else if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
            .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            == '<' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '!' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == '[' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'C' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'D' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'A' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(6 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'T' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(7 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'A' as i32
            && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(8 as std::ffi::c_int as isize) as std::ffi::c_int
                == '[' as i32
        {
            xmlParseCDSect(ctxt);
        } else if *cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '!' as i32
            && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == '-' as i32
            && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                == '-' as i32
        {
            xmlParseComment(ctxt);
            (*ctxt).instate = XML_PARSER_CONTENT;
        } else if *cur as std::ffi::c_int == '<' as i32 {
            xmlParseElement(ctxt);
        } else if *cur as std::ffi::c_int == '&' as i32 {
            xmlParseReference(ctxt);
        } else {
            xmlParseCharData(ctxt, 0 as std::ffi::c_int);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlSHRINK(ctxt);
        }
        if !(cons as std::ffi::c_ulong == (*(*ctxt).input).consumed && test == (*(*ctxt).input).cur)
        {
            continue;
        }
        xmlFatalErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"detected an error in element content\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlHaltParser(ctxt);
        break;
    }
}
#[no_mangle]
#[c2rust::src_loc = "9887:1"]
pub unsafe extern "C" fn xmlParseElement(mut ctxt: xmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut prefix: *const xmlChar = 0 as *const xmlChar;
    let mut URI: *const xmlChar = 0 as *const xmlChar;
    let mut node_info: xmlParserNodeInfo = _xmlParserNodeInfo {
        node: 0 as *const _xmlNode,
        begin_pos: 0,
        begin_line: 0,
        end_pos: 0,
        end_line: 0,
    };
    let mut line: std::ffi::c_int = 0;
    let mut tlen: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut nsNr: std::ffi::c_int = (*ctxt).nsNr;
    if (*ctxt).nameNr as std::ffi::c_uint > xmlParserMaxDepth
        && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
    {
        xmlFatalErrMsgInt(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"Excessive depth in document: %d use XML_PARSE_HUGE option\n\0" as *const u8
                as *const std::ffi::c_char,
            xmlParserMaxDepth as std::ffi::c_int,
        );
        xmlHaltParser(ctxt);
        return;
    }
    if (*ctxt).record_info != 0 {
        node_info.begin_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        node_info.begin_line = (*(*ctxt).input).line as std::ffi::c_ulong;
    }
    if (*ctxt).spaceNr == 0 as std::ffi::c_int {
        spacePush(ctxt, -(1 as std::ffi::c_int));
    } else if *(*ctxt).space == -(2 as std::ffi::c_int) {
        spacePush(ctxt, -(1 as std::ffi::c_int));
    } else {
        spacePush(ctxt, *(*ctxt).space);
    }
    line = (*(*ctxt).input).line;
    if (*ctxt).sax2 != 0 {
        name = xmlParseStartTag2(ctxt, &mut prefix, &mut URI, &mut tlen);
    } else {
        name = xmlParseStartTag(ctxt);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if name.is_null() {
        spacePop(ctxt);
        return;
    }
    namePush(ctxt, name);
    ret = (*ctxt).node;
    if (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*ctxt).node).is_null()
        && (*ctxt).node == (*(*ctxt).myDoc).children
    {
        (*ctxt).valid &= xmlValidateRoot(&mut (*ctxt).vctxt, (*ctxt).myDoc);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '>' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).sax2 != 0 {
            if !((*ctxt).sax).is_null()
                && ((*(*ctxt).sax).endElementNs).is_some()
                && (*ctxt).disableSAX == 0
            {
                ((*(*ctxt).sax).endElementNs).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                    prefix,
                    URI,
                );
            }
        } else if !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).endElement).is_some()
            && (*ctxt).disableSAX == 0
        {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        namePop(ctxt);
        spacePop(ctxt);
        if nsNr != (*ctxt).nsNr {
            nsPop(ctxt, (*ctxt).nsNr - nsNr);
        }
        if !ret.is_null() && (*ctxt).record_info != 0 {
            node_info.end_pos = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong);
            node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
            node_info.node = ret as *const _xmlNode;
            xmlParserAddNodeInfo(ctxt, &mut node_info);
        }
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
        (*(*ctxt).input).col += 1;
        (*(*ctxt).input).col;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
        (*(*ctxt).input).cur;
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    } else {
        xmlFatalErrMsgStrIntStr(
            ctxt,
            XML_ERR_GT_REQUIRED,
            b"Couldn't find end of Start Tag %s line %d\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            line,
            0 as *const xmlChar,
        );
        nodePop(ctxt);
        namePop(ctxt);
        spacePop(ctxt);
        if nsNr != (*ctxt).nsNr {
            nsPop(ctxt, (*ctxt).nsNr - nsNr);
        }
        if !ret.is_null() && (*ctxt).record_info != 0 {
            node_info.end_pos = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong);
            node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
            node_info.node = ret as *const _xmlNode;
            xmlParserAddNodeInfo(ctxt, &mut node_info);
        }
        return;
    }
    xmlParseContent(ctxt);
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
    {
        xmlFatalErrMsgStrIntStr(
            ctxt,
            XML_ERR_TAG_NOT_FINISHED,
            b"Premature end of data in tag %s line %d\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            line,
            0 as *const xmlChar,
        );
        nodePop(ctxt);
        namePop(ctxt);
        spacePop(ctxt);
        if nsNr != (*ctxt).nsNr {
            nsPop(ctxt, (*ctxt).nsNr - nsNr);
        }
        return;
    }
    if (*ctxt).sax2 != 0 {
        xmlParseEndTag2(ctxt, prefix, URI, line, (*ctxt).nsNr - nsNr, tlen);
        namePop(ctxt);
    } else {
        xmlParseEndTag1(ctxt, line);
    }
    if !ret.is_null() && (*ctxt).record_info != 0 {
        node_info.end_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
        node_info.node = ret as *const _xmlNode;
        xmlParserAddNodeInfo(ctxt, &mut node_info);
    }
}
#[no_mangle]
#[c2rust::src_loc = "10065:1"]
pub unsafe extern "C" fn xmlParseVersionNum(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 10 as std::ffi::c_int;
    let mut cur: xmlChar = 0;
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    cur = *(*(*ctxt).input).cur;
    if !(cur as std::ffi::c_int >= '0' as i32 && cur as std::ffi::c_int <= '9' as i32) {
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
        return 0 as *mut xmlChar;
    }
    let fresh130 = len;
    len = len + 1;
    *buf.offset(fresh130 as isize) = cur;
    xmlNextChar(ctxt);
    cur = *(*(*ctxt).input).cur;
    if cur as std::ffi::c_int != '.' as i32 {
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
        return 0 as *mut xmlChar;
    }
    let fresh131 = len;
    len = len + 1;
    *buf.offset(fresh131 as isize) = cur;
    xmlNextChar(ctxt);
    cur = *(*(*ctxt).input).cur;
    while cur as std::ffi::c_int >= '0' as i32 && cur as std::ffi::c_int <= '9' as i32 {
        if len + 1 as std::ffi::c_int >= size {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            size *= 2 as std::ffi::c_int;
            tmp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if tmp.is_null() {
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                return 0 as *mut xmlChar;
            }
            buf = tmp;
        }
        let fresh132 = len;
        len = len + 1;
        *buf.offset(fresh132 as isize) = cur;
        xmlNextChar(ctxt);
        cur = *(*(*ctxt).input).cur;
    }
    *buf.offset(len as isize) = 0 as xmlChar;
    return buf;
}
#[no_mangle]
#[c2rust::src_loc = "10126:1"]
pub unsafe extern "C" fn xmlParseVersionInfo(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut version: *mut xmlChar = 0 as *mut xmlChar;
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'v' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'e' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'r' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 's' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'i' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'o' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'n' as i32
    {
        (*ctxt).nbChars += 7 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 7 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '=' as i32 {
            xmlFatalErr(ctxt, XML_ERR_EQUAL_REQUIRED, 0 as *const std::ffi::c_char);
            return 0 as *mut xmlChar;
        }
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
            xmlNextChar(ctxt);
            version = xmlParseVersionNum(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
            } else {
                xmlNextChar(ctxt);
            }
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
            xmlNextChar(ctxt);
            version = xmlParseVersionNum(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
            } else {
                xmlNextChar(ctxt);
            }
        } else {
            xmlFatalErr(
                ctxt,
                XML_ERR_STRING_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
        }
    }
    return version;
}
#[no_mangle]
#[c2rust::src_loc = "10170:1"]
pub unsafe extern "C" fn xmlParseEncName(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 10 as std::ffi::c_int;
    let mut cur: xmlChar = 0;
    cur = *(*(*ctxt).input).cur;
    if cur as std::ffi::c_int >= 'a' as i32 && cur as std::ffi::c_int <= 'z' as i32
        || cur as std::ffi::c_int >= 'A' as i32 && cur as std::ffi::c_int <= 'Z' as i32
    {
        buf = xmlMallocAtomic.expect("non-null function pointer")(
            (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
        ) as *mut xmlChar;
        if buf.is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            return 0 as *mut xmlChar;
        }
        let fresh133 = len;
        len = len + 1;
        *buf.offset(fresh133 as isize) = cur;
        xmlNextChar(ctxt);
        cur = *(*(*ctxt).input).cur;
        while cur as std::ffi::c_int >= 'a' as i32 && cur as std::ffi::c_int <= 'z' as i32
            || cur as std::ffi::c_int >= 'A' as i32 && cur as std::ffi::c_int <= 'Z' as i32
            || cur as std::ffi::c_int >= '0' as i32 && cur as std::ffi::c_int <= '9' as i32
            || cur as std::ffi::c_int == '.' as i32
            || cur as std::ffi::c_int == '_' as i32
            || cur as std::ffi::c_int == '-' as i32
        {
            if len + 1 as std::ffi::c_int >= size {
                let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                size *= 2 as std::ffi::c_int;
                tmp = xmlRealloc.expect("non-null function pointer")(
                    buf as *mut std::ffi::c_void,
                    (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                ) as *mut xmlChar;
                if tmp.is_null() {
                    xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                    return 0 as *mut xmlChar;
                }
                buf = tmp;
            }
            let fresh134 = len;
            len = len + 1;
            *buf.offset(fresh134 as isize) = cur;
            xmlNextChar(ctxt);
            cur = *(*(*ctxt).input).cur;
            if cur as std::ffi::c_int == 0 as std::ffi::c_int {
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                {
                    xmlSHRINK(ctxt);
                }
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlGROW(ctxt);
                }
                cur = *(*(*ctxt).input).cur;
            }
        }
        *buf.offset(len as isize) = 0 as xmlChar;
    } else {
        xmlFatalErr(ctxt, XML_ERR_ENCODING_NAME, 0 as *const std::ffi::c_char);
    }
    return buf;
}
#[no_mangle]
#[c2rust::src_loc = "10235:1"]
pub unsafe extern "C" fn xmlParseEncodingDecl(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut encoding: *mut xmlChar = 0 as *mut xmlChar;
    xmlSkipBlankChars(ctxt);
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 'e' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'n' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'c' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'o' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'd' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'i' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'n' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'g' as i32
    {
        (*ctxt).nbChars += 8 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 8 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '=' as i32 {
            xmlFatalErr(ctxt, XML_ERR_EQUAL_REQUIRED, 0 as *const std::ffi::c_char);
            return 0 as *const xmlChar;
        }
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
            xmlNextChar(ctxt);
            encoding = xmlParseEncName(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(encoding as *mut std::ffi::c_void);
                return 0 as *const xmlChar;
            } else {
                xmlNextChar(ctxt);
            }
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
            xmlNextChar(ctxt);
            encoding = xmlParseEncName(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(encoding as *mut std::ffi::c_void);
                return 0 as *const xmlChar;
            } else {
                xmlNextChar(ctxt);
            }
        } else {
            xmlFatalErr(
                ctxt,
                XML_ERR_STRING_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
        }
        if (*ctxt).options & XML_PARSE_IGNORE_ENC as std::ffi::c_int != 0 {
            xmlFree.expect("non-null function pointer")(encoding as *mut std::ffi::c_void);
            return 0 as *const xmlChar;
        }
        if !encoding.is_null()
            && (xmlStrcasecmp(
                encoding,
                b"UTF-16\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
                || xmlStrcasecmp(
                    encoding,
                    b"UTF16\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0)
        {
            if ((*ctxt).encoding).is_null()
                && !((*(*ctxt).input).buf).is_null()
                && ((*(*(*ctxt).input).buf).encoder).is_null()
            {
                xmlFatalErrMsg(
                    ctxt,
                    XML_ERR_INVALID_ENCODING,
                    b"Document labelled UTF-16 but has UTF-8 content\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            if !((*ctxt).encoding).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*ctxt).encoding = encoding;
        } else if !encoding.is_null()
            && (xmlStrcasecmp(
                encoding,
                b"UTF-8\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
                || xmlStrcasecmp(
                    encoding,
                    b"UTF8\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0)
        {
            if !((*ctxt).encoding).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*ctxt).encoding = encoding;
        } else if !encoding.is_null() {
            let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
            if !((*(*ctxt).input).encoding).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*(*ctxt).input).encoding as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*(*ctxt).input).encoding = encoding;
            handler = xmlFindCharEncodingHandler(encoding as *const std::ffi::c_char);
            if !handler.is_null() {
                if xmlSwitchToEncoding(ctxt, handler) < 0 as std::ffi::c_int {
                    (*ctxt).errNo = XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int;
                    return 0 as *const xmlChar;
                }
            } else {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_UNSUPPORTED_ENCODING,
                    b"Unsupported encoding %s\n\0" as *const u8 as *const std::ffi::c_char,
                    encoding,
                );
                return 0 as *const xmlChar;
            }
        }
    }
    return encoding;
}
#[no_mangle]
#[c2rust::src_loc = "10367:1"]
pub unsafe extern "C" fn xmlParseSDDecl(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut standalone: std::ffi::c_int = -(2 as std::ffi::c_int);
    xmlSkipBlankChars(ctxt);
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == 's' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 't' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'a' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'n' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'd' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'a' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'o' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'n' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(9 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'e' as i32
    {
        (*ctxt).nbChars += 10 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(10 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 10 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '=' as i32 {
            xmlFatalErr(ctxt, XML_ERR_EQUAL_REQUIRED, 0 as *const std::ffi::c_char);
            return standalone;
        }
        xmlNextChar(ctxt);
        xmlSkipBlankChars(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
            xmlNextChar(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int == 'n' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'o' as i32
            {
                standalone = 0 as std::ffi::c_int;
                (*ctxt).nbChars += 2 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 2 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == 'y' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'e' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 's' as i32
            {
                standalone = 1 as std::ffi::c_int;
                (*ctxt).nbChars += 3 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 3 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            } else {
                xmlFatalErr(ctxt, XML_ERR_STANDALONE_VALUE, 0 as *const std::ffi::c_char);
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
            } else {
                xmlNextChar(ctxt);
            }
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
            xmlNextChar(ctxt);
            if *(*(*ctxt).input).cur as std::ffi::c_int == 'n' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'o' as i32
            {
                standalone = 0 as std::ffi::c_int;
                (*ctxt).nbChars += 2 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 2 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            } else if *(*(*ctxt).input).cur as std::ffi::c_int == 'y' as i32
                && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 'e' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 's' as i32
            {
                standalone = 1 as std::ffi::c_int;
                (*ctxt).nbChars += 3 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 3 as std::ffi::c_int;
                if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            } else {
                xmlFatalErr(ctxt, XML_ERR_STANDALONE_VALUE, 0 as *const std::ffi::c_char);
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32 {
                xmlFatalErr(
                    ctxt,
                    XML_ERR_STRING_NOT_CLOSED,
                    0 as *const std::ffi::c_char,
                );
            } else {
                xmlNextChar(ctxt);
            }
        } else {
            xmlFatalErr(
                ctxt,
                XML_ERR_STRING_NOT_STARTED,
                0 as *const std::ffi::c_char,
            );
        }
    }
    return standalone;
}
#[no_mangle]
#[c2rust::src_loc = "10429:1"]
pub unsafe extern "C" fn xmlParseXMLDecl(mut ctxt: xmlParserCtxtPtr) {
    let mut version: *mut xmlChar = 0 as *mut xmlChar;
    (*(*ctxt).input).standalone = -(2 as std::ffi::c_int);
    (*ctxt).nbChars += 5 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 5 as std::ffi::c_int;
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    if !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_SPACE_REQUIRED,
            b"Blank needed after '<?xml'\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlSkipBlankChars(ctxt);
    version = xmlParseVersionInfo(ctxt);
    if version.is_null() {
        xmlFatalErr(ctxt, XML_ERR_VERSION_MISSING, 0 as *const std::ffi::c_char);
    } else {
        if xmlStrEqual(
            version,
            b"1.0\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) == 0
        {
            if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int != 0 {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_UNKNOWN_VERSION,
                    b"Unsupported version '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    version,
                );
            } else if *version.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == '1' as i32
                && *version.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
            {
                xmlWarningMsg(
                    ctxt,
                    XML_WAR_UNKNOWN_VERSION,
                    b"Unsupported version '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    version,
                    0 as *const xmlChar,
                );
            } else {
                xmlFatalErrMsgStr(
                    ctxt,
                    XML_ERR_UNKNOWN_VERSION,
                    b"Unsupported version '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    version,
                );
            }
        }
        if !((*ctxt).version).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).version as *mut std::ffi::c_void);
        }
        (*ctxt).version = version;
    }
    if !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '>' as i32
        {
            (*ctxt).nbChars += 2 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 2 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            return;
        }
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_SPACE_REQUIRED,
            b"Blank needed here\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlParseEncodingDecl(ctxt);
    if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int
        || (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !((*(*ctxt).input).encoding).is_null()
        && !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '>' as i32
        {
            (*ctxt).nbChars += 2 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 2 as std::ffi::c_int;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            return;
        }
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_SPACE_REQUIRED,
            b"Blank needed here\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    xmlSkipBlankChars(ctxt);
    (*(*ctxt).input).standalone = xmlParseSDDecl(ctxt);
    xmlSkipBlankChars(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '?' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '>' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
        xmlFatalErr(
            ctxt,
            XML_ERR_XMLDECL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        xmlNextChar(ctxt);
    } else {
        xmlFatalErr(
            ctxt,
            XML_ERR_XMLDECL_NOT_FINISHED,
            0 as *const std::ffi::c_char,
        );
        while *(*(*ctxt).input).cur as std::ffi::c_int != 0
            && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
        {
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
            (*(*ctxt).input).cur;
        }
        xmlNextChar(ctxt);
    };
}
#[no_mangle]
#[c2rust::src_loc = "10544:1"]
pub unsafe extern "C" fn xmlParseMisc(mut ctxt: xmlParserCtxtPtr) {
    while (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        && (*(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '?' as i32
            || *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == '<' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '!' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '-' as i32
                && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar)
                    .offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '-' as i32
            || (*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                    && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int))
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '?' as i32
        {
            xmlParsePI(ctxt);
        } else if *(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            xmlNextChar(ctxt);
        } else {
            xmlParseComment(ctxt);
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "10574:1"]
pub unsafe extern "C" fn xmlParseDocument(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut start: [xmlChar; 4] = [0; 4];
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    xmlInitParser();
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    xmlDetectSAX2(ctxt);
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some() {
        ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
            (*ctxt).userData,
            __xmlDefaultSAXLocator(),
        );
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).encoding).is_null()
        && ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
            >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(
            &mut *start.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
            4 as std::ffi::c_int,
        );
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_DOCUMENT_EMPTY, 0 as *const std::ffi::c_char);
        return -(1 as std::ffi::c_int);
    }
    if (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
        < 35 as std::ffi::c_long
    {
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlGROW(ctxt);
        }
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0xa as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0xd as std::ffi::c_int)
    {
        xmlParseXMLDecl(ctxt);
        if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int
            || (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).standalone = (*(*ctxt).input).standalone;
        xmlSkipBlankChars(ctxt);
    } else {
        (*ctxt).version = xmlCharStrdup(b"1.0\0" as *const u8 as *const std::ffi::c_char);
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).startDocument).is_some()
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).startDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if !((*ctxt).myDoc).is_null()
        && !((*ctxt).input).is_null()
        && !((*(*ctxt).input).buf).is_null()
        && (*(*(*ctxt).input).buf).compressed >= 0 as std::ffi::c_int
    {
        (*(*ctxt).myDoc).compression = (*(*(*ctxt).input).buf).compressed;
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    xmlParseMisc(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'D' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'O' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'C' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(5 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'T' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(6 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'Y' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(7 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'P' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(8 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'E' as i32
    {
        (*ctxt).inSubset = 1 as std::ffi::c_int;
        xmlParseDocTypeDecl(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '[' as i32 {
            (*ctxt).instate = XML_PARSER_DTD;
            xmlParseInternalSubset(ctxt);
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
        }
        (*ctxt).inSubset = 2 as std::ffi::c_int;
        if !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).externalSubset).is_some()
            && (*ctxt).disableSAX == 0
        {
            ((*(*ctxt).sax).externalSubset).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ctxt).intSubName,
                (*ctxt).extSubSystem,
                (*ctxt).extSubURI,
            );
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).inSubset = 0 as std::ffi::c_int;
        xmlCleanSpecialAttr(ctxt);
        (*ctxt).instate = XML_PARSER_PROLOG;
        xmlParseMisc(ctxt);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32 {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_DOCUMENT_EMPTY,
            b"Start tag expected, '<' not found\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        (*ctxt).instate = XML_PARSER_CONTENT;
        xmlParseElement(ctxt);
        (*ctxt).instate = XML_PARSER_EPILOG;
        xmlParseMisc(ctxt);
        if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
            xmlFatalErr(ctxt, XML_ERR_DOCUMENT_END, 0 as *const std::ffi::c_char);
        }
        (*ctxt).instate = XML_PARSER_EOF;
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
        ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    if !((*ctxt).myDoc).is_null()
        && xmlStrEqual(
            (*(*ctxt).myDoc).version,
            b"SAX compatibility mode document\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) != 0
    {
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if (*ctxt).wellFormed != 0 && !((*ctxt).myDoc).is_null() {
        (*(*ctxt).myDoc).properties |= XML_DOC_WELLFORMED as std::ffi::c_int;
        if (*ctxt).valid != 0 {
            (*(*ctxt).myDoc).properties |= XML_DOC_DTDVALID as std::ffi::c_int;
        }
        if (*ctxt).nsWellFormed != 0 {
            (*(*ctxt).myDoc).properties |= XML_DOC_NSVALID as std::ffi::c_int;
        }
        if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int != 0 {
            (*(*ctxt).myDoc).properties |= XML_DOC_OLD10 as std::ffi::c_int;
        }
    }
    if (*ctxt).wellFormed == 0 {
        (*ctxt).valid = 0 as std::ffi::c_int;
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "10767:1"]
pub unsafe extern "C" fn xmlParseExtParsedEnt(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut start: [xmlChar; 4] = [0; 4];
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlDefaultSAXHandlerInit();
    xmlDetectSAX2(ctxt);
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some() {
        ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
            (*ctxt).userData,
            __xmlDefaultSAXLocator(),
        );
    }
    if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
        >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_DOCUMENT_EMPTY, 0 as *const std::ffi::c_char);
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0xa as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0xd as std::ffi::c_int)
    {
        xmlParseXMLDecl(ctxt);
        if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        xmlSkipBlankChars(ctxt);
    } else {
        (*ctxt).version = xmlCharStrdup(b"1.0\0" as *const u8 as *const std::ffi::c_char);
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).startDocument).is_some()
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).startDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).instate = XML_PARSER_CONTENT;
    (*ctxt).validate = 0 as std::ffi::c_int;
    (*ctxt).loadsubset = 0 as std::ffi::c_int;
    (*ctxt).depth = 0 as std::ffi::c_int;
    xmlParseContent(ctxt);
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
        ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    if (*ctxt).wellFormed == 0 {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "10884:1"]
unsafe extern "C" fn xmlParseLookupSequence(
    mut ctxt: xmlParserCtxtPtr,
    mut first: xmlChar,
    mut next: xmlChar,
    mut third: xmlChar,
) -> std::ffi::c_int {
    let mut base: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut in_0: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: *const xmlChar = 0 as *const xmlChar;
    in_0 = (*ctxt).input;
    if in_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    base = ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long as std::ffi::c_int;
    if base < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).checkIndex > base as std::ffi::c_long {
        base = (*ctxt).checkIndex as std::ffi::c_int;
    }
    if ((*in_0).buf).is_null() {
        buf = (*in_0).base;
        len = (*in_0).length;
    } else {
        buf = xmlBufContent((*(*in_0).buf).buffer as *const xmlBuf);
        len = xmlBufUse((*(*in_0).buf).buffer) as std::ffi::c_int;
    }
    if third != 0 {
        len -= 2 as std::ffi::c_int;
    } else if next != 0 {
        len -= 1;
        len;
    }
    let mut current_block_20: u64;
    while base < len {
        if *buf.offset(base as isize) as std::ffi::c_int == first as std::ffi::c_int {
            if third as std::ffi::c_int != 0 as std::ffi::c_int {
                if *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    != next as std::ffi::c_int
                    || *buf.offset((base + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                        != third as std::ffi::c_int
                {
                    current_block_20 = 1054647088692577877;
                } else {
                    current_block_20 = 2668756484064249700;
                }
            } else if next as std::ffi::c_int != 0 as std::ffi::c_int {
                if *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    != next as std::ffi::c_int
                {
                    current_block_20 = 1054647088692577877;
                } else {
                    current_block_20 = 2668756484064249700;
                }
            } else {
                current_block_20 = 2668756484064249700;
            }
            match current_block_20 {
                1054647088692577877 => {}
                _ => {
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    return (base as std::ffi::c_long
                        - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                        as std::ffi::c_int;
                }
            }
        }
        base += 1;
        base;
    }
    (*ctxt).checkIndex = base as std::ffi::c_long;
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "10956:1"]
unsafe extern "C" fn xmlParseGetLasts(
    mut ctxt: xmlParserCtxtPtr,
    mut lastlt: *mut *const xmlChar,
    mut lastgt: *mut *const xmlChar,
) {
    let mut tmp: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() || lastlt.is_null() || lastgt.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Internal error: xmlParseGetLasts\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if (*ctxt).progressive != 0 as std::ffi::c_int && (*ctxt).inputNr == 1 as std::ffi::c_int {
        tmp = (*(*ctxt).input).end;
        tmp = tmp.offset(-1);
        tmp;
        while tmp >= (*(*ctxt).input).base && *tmp as std::ffi::c_int != '<' as i32 {
            tmp = tmp.offset(-1);
            tmp;
        }
        if tmp < (*(*ctxt).input).base {
            *lastlt = 0 as *const xmlChar;
            *lastgt = 0 as *const xmlChar;
        } else {
            *lastlt = tmp;
            tmp = tmp.offset(1);
            tmp;
            while tmp < (*(*ctxt).input).end && *tmp as std::ffi::c_int != '>' as i32 {
                if *tmp as std::ffi::c_int == '\'' as i32 {
                    tmp = tmp.offset(1);
                    tmp;
                    while tmp < (*(*ctxt).input).end && *tmp as std::ffi::c_int != '\'' as i32 {
                        tmp = tmp.offset(1);
                        tmp;
                    }
                    if tmp < (*(*ctxt).input).end {
                        tmp = tmp.offset(1);
                        tmp;
                    }
                } else if *tmp as std::ffi::c_int == '"' as i32 {
                    tmp = tmp.offset(1);
                    tmp;
                    while tmp < (*(*ctxt).input).end && *tmp as std::ffi::c_int != '"' as i32 {
                        tmp = tmp.offset(1);
                        tmp;
                    }
                    if tmp < (*(*ctxt).input).end {
                        tmp = tmp.offset(1);
                        tmp;
                    }
                } else {
                    tmp = tmp.offset(1);
                    tmp;
                }
            }
            if tmp < (*(*ctxt).input).end {
                *lastgt = tmp;
            } else {
                tmp = *lastlt;
                tmp = tmp.offset(-1);
                tmp;
                while tmp >= (*(*ctxt).input).base && *tmp as std::ffi::c_int != '>' as i32 {
                    tmp = tmp.offset(-1);
                    tmp;
                }
                if tmp >= (*(*ctxt).input).base {
                    *lastgt = tmp;
                } else {
                    *lastgt = 0 as *const xmlChar;
                }
            }
        }
    } else {
        *lastlt = 0 as *const xmlChar;
        *lastgt = 0 as *const xmlChar;
    };
}
#[c2rust::src_loc = "11016:1"]
unsafe extern "C" fn xmlCheckCdataPush(
    mut utf: *const xmlChar,
    mut len: std::ffi::c_int,
    mut complete: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ix: std::ffi::c_int = 0;
    let mut c: std::ffi::c_uchar = 0;
    let mut codepoint: std::ffi::c_int = 0;
    if utf.is_null() || len <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    ix = 0 as std::ffi::c_int;
    while ix < len {
        c = *utf.offset(ix as isize) as std::ffi::c_uchar;
        if c as std::ffi::c_int & 0x80 as std::ffi::c_int == 0 as std::ffi::c_int {
            if c as std::ffi::c_int >= 0x20 as std::ffi::c_int {
                ix += 1;
                ix;
            } else if c as std::ffi::c_int == 0xa as std::ffi::c_int
                || c as std::ffi::c_int == 0xd as std::ffi::c_int
                || c as std::ffi::c_int == 0x9 as std::ffi::c_int
            {
                ix += 1;
                ix;
            } else {
                return -ix;
            }
        } else if c as std::ffi::c_int & 0xe0 as std::ffi::c_int == 0xc0 as std::ffi::c_int {
            if ix + 2 as std::ffi::c_int > len {
                return if complete != 0 { -ix } else { ix };
            }
            if *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
            {
                return -ix;
            }
            codepoint = (*utf.offset(ix as isize) as std::ffi::c_int & 0x1f as std::ffi::c_int)
                << 6 as std::ffi::c_int;
            codepoint |= *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int;
            if if codepoint < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= codepoint && codepoint <= 0xa as std::ffi::c_int
                    || codepoint == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= codepoint) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= codepoint && codepoint <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            } == 0
            {
                return -ix;
            }
            ix += 2 as std::ffi::c_int;
        } else if c as std::ffi::c_int & 0xf0 as std::ffi::c_int == 0xe0 as std::ffi::c_int {
            if ix + 3 as std::ffi::c_int > len {
                return if complete != 0 { -ix } else { ix };
            }
            if *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
                || *utf.offset((ix + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
            {
                return -ix;
            }
            codepoint = (*utf.offset(ix as isize) as std::ffi::c_int & 0xf as std::ffi::c_int)
                << 12 as std::ffi::c_int;
            codepoint |= (*utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int)
                << 6 as std::ffi::c_int;
            codepoint |= *utf.offset((ix + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int;
            if if codepoint < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= codepoint && codepoint <= 0xa as std::ffi::c_int
                    || codepoint == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= codepoint) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= codepoint && codepoint <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            } == 0
            {
                return -ix;
            }
            ix += 3 as std::ffi::c_int;
        } else if c as std::ffi::c_int & 0xf8 as std::ffi::c_int == 0xf0 as std::ffi::c_int {
            if ix + 4 as std::ffi::c_int > len {
                return if complete != 0 { -ix } else { ix };
            }
            if *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
                || *utf.offset((ix + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
                || *utf.offset((ix + 3 as std::ffi::c_int) as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
            {
                return -ix;
            }
            codepoint = (*utf.offset(ix as isize) as std::ffi::c_int & 0x7 as std::ffi::c_int)
                << 18 as std::ffi::c_int;
            codepoint |= (*utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int)
                << 12 as std::ffi::c_int;
            codepoint |= (*utf.offset((ix + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int)
                << 6 as std::ffi::c_int;
            codepoint |= *utf.offset((ix + 3 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0x3f as std::ffi::c_int;
            if if codepoint < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= codepoint && codepoint <= 0xa as std::ffi::c_int
                    || codepoint == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= codepoint) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= codepoint && codepoint <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= codepoint
                        && codepoint <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            } == 0
            {
                return -ix;
            }
            ix += 4 as std::ffi::c_int;
        } else {
            return -ix;
        }
    }
    return ix;
}
#[c2rust::src_loc = "11082:1"]
unsafe extern "C" fn xmlParseTryOrFinish(
    mut ctxt: xmlParserCtxtPtr,
    mut terminate: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut avail: std::ffi::c_int = 0;
    let mut tlen: std::ffi::c_int = 0;
    let mut cur: xmlChar = 0;
    let mut next: xmlChar = 0;
    let mut lastlt: *const xmlChar = 0 as *const xmlChar;
    let mut lastgt: *const xmlChar = 0 as *const xmlChar;
    if ((*ctxt).input).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*ctxt).input).is_null()
        && ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > 4096 as std::ffi::c_long
    {
        xmlSHRINK(ctxt);
        (*ctxt).checkIndex = 0 as std::ffi::c_long;
    }
    xmlParseGetLasts(ctxt, &mut lastlt, &mut lastgt);
    loop {
        if !((*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int) {
            current_block = 5619783187953269324;
            break;
        }
        if (*ctxt).errNo != XML_ERR_OK as std::ffi::c_int
            && (*ctxt).disableSAX == 1 as std::ffi::c_int
        {
            return 0 as std::ffi::c_int;
        }
        if ((*ctxt).input).is_null() {
            current_block = 5619783187953269324;
            break;
        }
        if ((*(*ctxt).input).buf).is_null() {
            avail = ((*(*ctxt).input).length as std::ffi::c_long
                - ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long)
                as std::ffi::c_int;
        } else {
            if (*ctxt).instate as std::ffi::c_int != XML_PARSER_START as std::ffi::c_int
                && !((*(*(*ctxt).input).buf).raw).is_null()
                && xmlBufIsEmpty((*(*(*ctxt).input).buf).raw) == 0 as std::ffi::c_int
            {
                let mut base: size_t =
                    xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
                let mut current: size_t = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as size_t;
                xmlParserInputBufferPush(
                    (*(*ctxt).input).buf,
                    0 as std::ffi::c_int,
                    b"\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlBufSetInputBaseCur((*(*(*ctxt).input).buf).buffer, (*ctxt).input, base, current);
            }
            avail = (xmlBufUse((*(*(*ctxt).input).buf).buffer))
                .wrapping_sub(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as size_t) as std::ffi::c_int;
        }
        if avail < 1 as std::ffi::c_int {
            current_block = 5619783187953269324;
            break;
        }
        match (*ctxt).instate as std::ffi::c_int {
            -1 => {
                current_block = 5619783187953269324;
                break;
            }
            0 => {
                if (*ctxt).charset == XML_CHAR_ENCODING_NONE as std::ffi::c_int {
                    let mut start: [xmlChar; 4] = [0; 4];
                    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
                    if avail < 4 as std::ffi::c_int {
                        current_block = 5619783187953269324;
                        break;
                    }
                    start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
                    start[1 as std::ffi::c_int as usize] =
                        *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                    start[2 as std::ffi::c_int as usize] =
                        *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                    start[3 as std::ffi::c_int as usize] =
                        *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
                    enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
                    xmlSwitchEncoding(ctxt, enc);
                } else {
                    if avail < 2 as std::ffi::c_int {
                        current_block = 5619783187953269324;
                        break;
                    }
                    cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                    next = *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == 0 as std::ffi::c_int {
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some()
                        {
                            ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
                                (*ctxt).userData,
                                __xmlDefaultSAXLocator(),
                            );
                        }
                        xmlFatalErr(ctxt, XML_ERR_DOCUMENT_EMPTY, 0 as *const std::ffi::c_char);
                        xmlHaltParser(ctxt);
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                            ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                                (*ctxt).userData,
                            );
                        }
                        current_block = 5619783187953269324;
                        break;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '?' as i32
                    {
                        if avail < 5 as std::ffi::c_int {
                            return ret;
                        }
                        if terminate == 0
                            && xmlParseLookupSequence(
                                ctxt,
                                '?' as i32 as xmlChar,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                            ) < 0 as std::ffi::c_int
                        {
                            return ret;
                        }
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some()
                        {
                            ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
                                (*ctxt).userData,
                                __xmlDefaultSAXLocator(),
                            );
                        }
                        if *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'x' as i32
                            && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == 'm' as i32
                            && *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == 'l' as i32
                            && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int
                                    <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                    && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        <= 0xa as std::ffi::c_int
                                || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    == 0xd as std::ffi::c_int)
                        {
                            ret += 5 as std::ffi::c_int;
                            xmlParseXMLDecl(ctxt);
                            if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int {
                                xmlHaltParser(ctxt);
                                return 0 as std::ffi::c_int;
                            }
                            (*ctxt).standalone = (*(*ctxt).input).standalone;
                            if ((*ctxt).encoding).is_null()
                                && !((*(*ctxt).input).encoding).is_null()
                            {
                                (*ctxt).encoding = xmlStrdup((*(*ctxt).input).encoding);
                            }
                            if !((*ctxt).sax).is_null()
                                && ((*(*ctxt).sax).startDocument).is_some()
                                && (*ctxt).disableSAX == 0
                            {
                                ((*(*ctxt).sax).startDocument).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                );
                            }
                            (*ctxt).instate = XML_PARSER_MISC;
                        } else {
                            (*ctxt).version =
                                xmlCharStrdup(b"1.0\0" as *const u8 as *const std::ffi::c_char);
                            if !((*ctxt).sax).is_null()
                                && ((*(*ctxt).sax).startDocument).is_some()
                                && (*ctxt).disableSAX == 0
                            {
                                ((*(*ctxt).sax).startDocument).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                );
                            }
                            (*ctxt).instate = XML_PARSER_MISC;
                        }
                    } else {
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some()
                        {
                            ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
                                (*ctxt).userData,
                                __xmlDefaultSAXLocator(),
                            );
                        }
                        (*ctxt).version =
                            xmlCharStrdup(b"1.0\0" as *const u8 as *const std::ffi::c_char);
                        if ((*ctxt).version).is_null() {
                            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
                        } else {
                            if !((*ctxt).sax).is_null()
                                && ((*(*ctxt).sax).startDocument).is_some()
                                && (*ctxt).disableSAX == 0
                            {
                                ((*(*ctxt).sax).startDocument).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                );
                            }
                            (*ctxt).instate = XML_PARSER_MISC;
                        }
                    }
                }
            }
            6 => {
                let mut name: *const xmlChar = 0 as *const xmlChar;
                let mut prefix: *const xmlChar = 0 as *const xmlChar;
                let mut URI: *const xmlChar = 0 as *const xmlChar;
                let mut nsNr: std::ffi::c_int = (*ctxt).nsNr;
                if avail < 2 as std::ffi::c_int && (*ctxt).inputNr == 1 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                if cur as std::ffi::c_int != '<' as i32 {
                    xmlFatalErr(ctxt, XML_ERR_DOCUMENT_EMPTY, 0 as *const std::ffi::c_char);
                    xmlHaltParser(ctxt);
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                        ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                            (*ctxt).userData,
                        );
                    }
                    current_block = 5619783187953269324;
                    break;
                } else {
                    if terminate == 0 {
                        if (*ctxt).progressive != 0 {
                            if lastgt.is_null() || (*(*ctxt).input).cur >= lastgt {
                                current_block = 5619783187953269324;
                                break;
                            }
                        } else if xmlParseLookupSequence(
                            ctxt,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                            0 as xmlChar,
                        ) < 0 as std::ffi::c_int
                        {
                            current_block = 5619783187953269324;
                            break;
                        }
                    }
                    if (*ctxt).spaceNr == 0 as std::ffi::c_int {
                        spacePush(ctxt, -(1 as std::ffi::c_int));
                    } else if *(*ctxt).space == -(2 as std::ffi::c_int) {
                        spacePush(ctxt, -(1 as std::ffi::c_int));
                    } else {
                        spacePush(ctxt, *(*ctxt).space);
                    }
                    if (*ctxt).sax2 != 0 {
                        name = xmlParseStartTag2(ctxt, &mut prefix, &mut URI, &mut tlen);
                    } else {
                        name = xmlParseStartTag(ctxt);
                    }
                    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                        current_block = 5619783187953269324;
                        break;
                    }
                    if name.is_null() {
                        spacePop(ctxt);
                        xmlHaltParser(ctxt);
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                            ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                                (*ctxt).userData,
                            );
                        }
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        if (*ctxt).validate != 0
                            && (*ctxt).wellFormed != 0
                            && !((*ctxt).myDoc).is_null()
                            && !((*ctxt).node).is_null()
                            && (*ctxt).node == (*(*ctxt).myDoc).children
                        {
                            (*ctxt).valid &= xmlValidateRoot(&mut (*ctxt).vctxt, (*ctxt).myDoc);
                        }
                        if *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
                            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == '>' as i32
                        {
                            (*ctxt).nbChars += 2 as std::ffi::c_long;
                            (*(*ctxt).input).cur =
                                ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
                            (*(*ctxt).input).col += 2 as std::ffi::c_int;
                            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                            }
                            if (*ctxt).sax2 != 0 {
                                if !((*ctxt).sax).is_null()
                                    && ((*(*ctxt).sax).endElementNs).is_some()
                                    && (*ctxt).disableSAX == 0
                                {
                                    ((*(*ctxt).sax).endElementNs)
                                        .expect("non-null function pointer")(
                                        (*ctxt).userData,
                                        name,
                                        prefix,
                                        URI,
                                    );
                                }
                                if (*ctxt).nsNr - nsNr > 0 as std::ffi::c_int {
                                    nsPop(ctxt, (*ctxt).nsNr - nsNr);
                                }
                            } else if !((*ctxt).sax).is_null()
                                && ((*(*ctxt).sax).endElement).is_some()
                                && (*ctxt).disableSAX == 0
                            {
                                ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    name,
                                );
                            }
                            if (*ctxt).instate as std::ffi::c_int
                                == XML_PARSER_EOF as std::ffi::c_int
                            {
                                current_block = 5619783187953269324;
                                break;
                            }
                            spacePop(ctxt);
                            if (*ctxt).nameNr == 0 as std::ffi::c_int {
                                (*ctxt).instate = XML_PARSER_EPILOG;
                            } else {
                                (*ctxt).instate = XML_PARSER_CONTENT;
                            }
                            (*ctxt).progressive = 1 as std::ffi::c_int;
                        } else {
                            if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
                                xmlNextChar(ctxt);
                            } else {
                                xmlFatalErrMsgStr(
                                    ctxt,
                                    XML_ERR_GT_REQUIRED,
                                    b"Couldn't find end of Start Tag %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    name,
                                );
                                nodePop(ctxt);
                                spacePop(ctxt);
                            }
                            if (*ctxt).sax2 != 0 {
                                nameNsPush(ctxt, name, prefix, URI, (*ctxt).nsNr - nsNr);
                            } else {
                                namePush(ctxt, name);
                            }
                            (*ctxt).instate = XML_PARSER_CONTENT;
                            (*ctxt).progressive = 1 as std::ffi::c_int;
                        }
                    }
                }
            }
            7 => {
                let mut test: *const xmlChar = 0 as *const xmlChar;
                let mut cons: std::ffi::c_uint = 0;
                if avail < 2 as std::ffi::c_int && (*ctxt).inputNr == 1 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                next = *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                test = (*(*ctxt).input).cur;
                cons = (*(*ctxt).input).consumed as std::ffi::c_uint;
                if cur as std::ffi::c_int == '<' as i32 && next as std::ffi::c_int == '/' as i32 {
                    (*ctxt).instate = XML_PARSER_END_TAG;
                } else {
                    if cur as std::ffi::c_int == '<' as i32 && next as std::ffi::c_int == '?' as i32
                    {
                        if terminate == 0
                            && xmlParseLookupSequence(
                                ctxt,
                                '?' as i32 as xmlChar,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                            ) < 0 as std::ffi::c_int
                        {
                            (*ctxt).progressive = XML_PARSER_PI as std::ffi::c_int;
                            current_block = 5619783187953269324;
                            break;
                        } else {
                            xmlParsePI(ctxt);
                            (*ctxt).instate = XML_PARSER_CONTENT;
                            (*ctxt).progressive = 1 as std::ffi::c_int;
                        }
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int != '!' as i32
                    {
                        (*ctxt).instate = XML_PARSER_START_TAG;
                        continue;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '-' as i32
                        && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '-' as i32
                    {
                        let mut term: std::ffi::c_int = 0;
                        if avail < 4 as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*(*ctxt).input).cur =
                            ((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize);
                        term = xmlParseLookupSequence(
                            ctxt,
                            '-' as i32 as xmlChar,
                            '-' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                        );
                        (*(*ctxt).input).cur =
                            ((*(*ctxt).input).cur).offset(-(4 as std::ffi::c_int as isize));
                        if terminate == 0 && term < 0 as std::ffi::c_int {
                            (*ctxt).progressive = XML_PARSER_COMMENT as std::ffi::c_int;
                            current_block = 5619783187953269324;
                            break;
                        } else {
                            xmlParseComment(ctxt);
                            (*ctxt).instate = XML_PARSER_CONTENT;
                            (*ctxt).progressive = 1 as std::ffi::c_int;
                        }
                    } else if cur as std::ffi::c_int == '<' as i32
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '!' as i32
                        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '[' as i32
                        && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'C' as i32
                        && *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'D' as i32
                        && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'A' as i32
                        && *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'T' as i32
                        && *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == 'A' as i32
                        && *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '[' as i32
                    {
                        (*ctxt).nbChars += 9 as std::ffi::c_long;
                        (*(*ctxt).input).cur =
                            ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
                        (*(*ctxt).input).col += 9 as std::ffi::c_int;
                        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                        }
                        (*ctxt).instate = XML_PARSER_CDATA_SECTION;
                        continue;
                    } else {
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '!' as i32
                            && avail < 9 as std::ffi::c_int
                        {
                            current_block = 5619783187953269324;
                            break;
                        }
                        if cur as std::ffi::c_int == '&' as i32 {
                            if terminate == 0
                                && xmlParseLookupSequence(
                                    ctxt,
                                    ';' as i32 as xmlChar,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                ) < 0 as std::ffi::c_int
                            {
                                current_block = 5619783187953269324;
                                break;
                            }
                            xmlParseReference(ctxt);
                        } else {
                            if (*ctxt).inputNr == 1 as std::ffi::c_int
                                && avail < 300 as std::ffi::c_int
                            {
                                if terminate == 0 {
                                    if (*ctxt).progressive != 0 {
                                        if lastlt.is_null() || (*(*ctxt).input).cur > lastlt {
                                            current_block = 5619783187953269324;
                                            break;
                                        }
                                    } else if xmlParseLookupSequence(
                                        ctxt,
                                        '<' as i32 as xmlChar,
                                        0 as xmlChar,
                                        0 as xmlChar,
                                    ) < 0 as std::ffi::c_int
                                    {
                                        current_block = 5619783187953269324;
                                        break;
                                    }
                                }
                            }
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            xmlParseCharData(ctxt, 0 as std::ffi::c_int);
                        }
                    }
                    if !(cons as std::ffi::c_ulong == (*(*ctxt).input).consumed
                        && test == (*(*ctxt).input).cur)
                    {
                        continue;
                    }
                    xmlFatalErr(
                        ctxt,
                        XML_ERR_INTERNAL_ERROR,
                        b"detected an error in element content\n\0" as *const u8
                            as *const std::ffi::c_char,
                    );
                    xmlHaltParser(ctxt);
                }
            }
            9 => {
                if avail < 2 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                if terminate == 0 {
                    if (*ctxt).progressive != 0 {
                        if lastgt.is_null() || (*(*ctxt).input).cur >= lastgt {
                            current_block = 5619783187953269324;
                            break;
                        }
                    } else if xmlParseLookupSequence(
                        ctxt,
                        '>' as i32 as xmlChar,
                        0 as xmlChar,
                        0 as xmlChar,
                    ) < 0 as std::ffi::c_int
                    {
                        current_block = 5619783187953269324;
                        break;
                    }
                }
                if (*ctxt).sax2 != 0 {
                    xmlParseEndTag2(
                        ctxt,
                        *((*ctxt).pushTab).offset(
                            ((*ctxt).nameNr * 3 as std::ffi::c_int - 3 as std::ffi::c_int) as isize,
                        ) as *const xmlChar,
                        *((*ctxt).pushTab).offset(
                            ((*ctxt).nameNr * 3 as std::ffi::c_int - 2 as std::ffi::c_int) as isize,
                        ) as *const xmlChar,
                        0 as std::ffi::c_int,
                        *((*ctxt).pushTab).offset(
                            ((*ctxt).nameNr * 3 as std::ffi::c_int - 1 as std::ffi::c_int) as isize,
                        ) as ptrdiff_t as std::ffi::c_int,
                        0 as std::ffi::c_int,
                    );
                    nameNsPop(ctxt);
                } else {
                    xmlParseEndTag1(ctxt, 0 as std::ffi::c_int);
                }
                if !((*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int) {
                    if (*ctxt).nameNr == 0 as std::ffi::c_int {
                        (*ctxt).instate = XML_PARSER_EPILOG;
                    } else {
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    }
                }
            }
            8 => {
                let mut base_0: std::ffi::c_int = 0;
                base_0 = xmlParseLookupSequence(
                    ctxt,
                    ']' as i32 as xmlChar,
                    ']' as i32 as xmlChar,
                    '>' as i32 as xmlChar,
                );
                if base_0 < 0 as std::ffi::c_int {
                    if !(avail >= 300 as std::ffi::c_int + 2 as std::ffi::c_int) {
                        current_block = 5619783187953269324;
                        break;
                    }
                    let mut tmp: std::ffi::c_int = 0;
                    tmp = xmlCheckCdataPush(
                        (*(*ctxt).input).cur,
                        300 as std::ffi::c_int,
                        0 as std::ffi::c_int,
                    );
                    if tmp < 0 as std::ffi::c_int {
                        tmp = -tmp;
                        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(tmp as isize);
                        current_block = 6361878776680590135;
                        break;
                    } else {
                        if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
                            if ((*(*ctxt).sax).cdataBlock).is_some() {
                                ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    (*(*ctxt).input).cur,
                                    tmp,
                                );
                            } else if ((*(*ctxt).sax).characters).is_some() {
                                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    (*(*ctxt).input).cur,
                                    tmp,
                                );
                            }
                        }
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        let mut skipl: std::ffi::c_int = 0;
                        skipl = 0 as std::ffi::c_int;
                        while skipl < tmp {
                            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                                (*(*ctxt).input).line += 1;
                                (*(*ctxt).input).line;
                                (*(*ctxt).input).col = 1 as std::ffi::c_int;
                            } else {
                                (*(*ctxt).input).col += 1;
                                (*(*ctxt).input).col;
                            }
                            (*ctxt).nbChars += 1;
                            (*ctxt).nbChars;
                            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
                            (*(*ctxt).input).cur;
                            skipl += 1;
                            skipl;
                        }
                        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                        }
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                        current_block = 5619783187953269324;
                        break;
                    }
                } else {
                    let mut tmp_0: std::ffi::c_int = 0;
                    tmp_0 = xmlCheckCdataPush((*(*ctxt).input).cur, base_0, 1 as std::ffi::c_int);
                    if tmp_0 < 0 as std::ffi::c_int || tmp_0 != base_0 {
                        tmp_0 = -tmp_0;
                        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(tmp_0 as isize);
                        current_block = 6361878776680590135;
                        break;
                    } else {
                        if !((*ctxt).sax).is_null()
                            && base_0 == 0 as std::ffi::c_int
                            && ((*(*ctxt).sax).cdataBlock).is_some()
                            && (*ctxt).disableSAX == 0
                        {
                            if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                                as std::ffi::c_long
                                >= 9 as std::ffi::c_long
                                && strncmp(
                                    &*((*(*ctxt).input).cur)
                                        .offset(-(9 as std::ffi::c_int) as isize)
                                        as *const xmlChar
                                        as *const std::ffi::c_char,
                                    b"<![CDATA[\0" as *const u8 as *const std::ffi::c_char,
                                    9 as size_t,
                                ) == 0
                            {
                                ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                    0 as std::ffi::c_int,
                                );
                            }
                        } else if !((*ctxt).sax).is_null()
                            && base_0 > 0 as std::ffi::c_int
                            && (*ctxt).disableSAX == 0
                        {
                            if ((*(*ctxt).sax).cdataBlock).is_some() {
                                ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    (*(*ctxt).input).cur,
                                    base_0,
                                );
                            } else if ((*(*ctxt).sax).characters).is_some() {
                                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    (*(*ctxt).input).cur,
                                    base_0,
                                );
                            }
                        }
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        let mut skipl_0: std::ffi::c_int = 0;
                        skipl_0 = 0 as std::ffi::c_int;
                        while skipl_0 < base_0 + 3 as std::ffi::c_int {
                            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                                (*(*ctxt).input).line += 1;
                                (*(*ctxt).input).line;
                                (*(*ctxt).input).col = 1 as std::ffi::c_int;
                            } else {
                                (*(*ctxt).input).col += 1;
                                (*(*ctxt).input).col;
                            }
                            (*ctxt).nbChars += 1;
                            (*ctxt).nbChars;
                            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
                            (*(*ctxt).input).cur;
                            skipl_0 += 1;
                            skipl_0;
                        }
                        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                        }
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    }
                }
            }
            1 => {
                xmlSkipBlankChars(ctxt);
                if ((*(*ctxt).input).buf).is_null() {
                    avail = ((*(*ctxt).input).length as std::ffi::c_long
                        - ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long) as std::ffi::c_int;
                } else {
                    avail = (xmlBufUse((*(*(*ctxt).input).buf).buffer))
                        .wrapping_sub(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long as size_t)
                        as std::ffi::c_int;
                }
                if avail < 2 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                next = *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                if cur as std::ffi::c_int == '<' as i32 && next as std::ffi::c_int == '?' as i32 {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '?' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_PI as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParsePI(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_MISC;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    }
                } else if cur as std::ffi::c_int == '<' as i32
                    && next as std::ffi::c_int == '!' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                    && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '-' as i32 as xmlChar,
                            '-' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_COMMENT as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParseComment(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_MISC;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    }
                } else if cur as std::ffi::c_int == '<' as i32
                    && next as std::ffi::c_int == '!' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'D' as i32
                    && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'O' as i32
                    && *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'C' as i32
                    && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'T' as i32
                    && *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'Y' as i32
                    && *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'P' as i32
                    && *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == 'E' as i32
                {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                            0 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_DTD as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        (*ctxt).inSubset = 1 as std::ffi::c_int;
                        (*ctxt).progressive = 0 as std::ffi::c_int;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                        xmlParseDocTypeDecl(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        if *(*(*ctxt).input).cur as std::ffi::c_int == '[' as i32 {
                            (*ctxt).instate = XML_PARSER_DTD;
                        } else {
                            (*ctxt).inSubset = 2 as std::ffi::c_int;
                            if !((*ctxt).sax).is_null()
                                && (*ctxt).disableSAX == 0
                                && ((*(*ctxt).sax).externalSubset).is_some()
                            {
                                ((*(*ctxt).sax).externalSubset).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                    (*ctxt).intSubName,
                                    (*ctxt).extSubSystem,
                                    (*ctxt).extSubURI,
                                );
                            }
                            (*ctxt).inSubset = 0 as std::ffi::c_int;
                            xmlCleanSpecialAttr(ctxt);
                            (*ctxt).instate = XML_PARSER_PROLOG;
                        }
                    }
                } else {
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && avail < 9 as std::ffi::c_int
                    {
                        current_block = 5619783187953269324;
                        break;
                    }
                    (*ctxt).instate = XML_PARSER_START_TAG;
                    (*ctxt).progressive = XML_PARSER_START_TAG as std::ffi::c_int;
                    xmlParseGetLasts(ctxt, &mut lastlt, &mut lastgt);
                }
            }
            4 => {
                xmlSkipBlankChars(ctxt);
                if ((*(*ctxt).input).buf).is_null() {
                    avail = ((*(*ctxt).input).length as std::ffi::c_long
                        - ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long) as std::ffi::c_int;
                } else {
                    avail = (xmlBufUse((*(*(*ctxt).input).buf).buffer))
                        .wrapping_sub(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long as size_t)
                        as std::ffi::c_int;
                }
                if avail < 2 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                next = *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                if cur as std::ffi::c_int == '<' as i32 && next as std::ffi::c_int == '?' as i32 {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '?' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_PI as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParsePI(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_PROLOG;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                    }
                } else if cur as std::ffi::c_int == '<' as i32
                    && next as std::ffi::c_int == '!' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                    && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '-' as i32 as xmlChar,
                            '-' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_COMMENT as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParseComment(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_PROLOG;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                    }
                } else {
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && avail < 4 as std::ffi::c_int
                    {
                        current_block = 5619783187953269324;
                        break;
                    }
                    (*ctxt).instate = XML_PARSER_START_TAG;
                    if (*ctxt).progressive == 0 as std::ffi::c_int {
                        (*ctxt).progressive = XML_PARSER_START_TAG as std::ffi::c_int;
                    }
                    xmlParseGetLasts(ctxt, &mut lastlt, &mut lastgt);
                }
            }
            14 => {
                xmlSkipBlankChars(ctxt);
                if ((*(*ctxt).input).buf).is_null() {
                    avail = ((*(*ctxt).input).length as std::ffi::c_long
                        - ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long) as std::ffi::c_int;
                } else {
                    avail = (xmlBufUse((*(*(*ctxt).input).buf).buffer))
                        .wrapping_sub(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                            as std::ffi::c_long as size_t)
                        as std::ffi::c_int;
                }
                if avail < 2 as std::ffi::c_int {
                    current_block = 5619783187953269324;
                    break;
                }
                cur = *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize);
                next = *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                if cur as std::ffi::c_int == '<' as i32 && next as std::ffi::c_int == '?' as i32 {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '?' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_PI as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParsePI(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_EPILOG;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                    }
                } else if cur as std::ffi::c_int == '<' as i32
                    && next as std::ffi::c_int == '!' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                    && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                {
                    if terminate == 0
                        && xmlParseLookupSequence(
                            ctxt,
                            '-' as i32 as xmlChar,
                            '-' as i32 as xmlChar,
                            '>' as i32 as xmlChar,
                        ) < 0 as std::ffi::c_int
                    {
                        (*ctxt).progressive = XML_PARSER_COMMENT as std::ffi::c_int;
                        current_block = 5619783187953269324;
                        break;
                    } else {
                        xmlParseComment(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_EPILOG;
                        (*ctxt).progressive = 1 as std::ffi::c_int;
                    }
                } else {
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && avail < 4 as std::ffi::c_int
                    {
                        current_block = 5619783187953269324;
                        break;
                    }
                    xmlFatalErr(ctxt, XML_ERR_DOCUMENT_END, 0 as *const std::ffi::c_char);
                    xmlHaltParser(ctxt);
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                        ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                            (*ctxt).userData,
                        );
                    }
                    current_block = 5619783187953269324;
                    break;
                }
            }
            3 => {
                let mut base_1: std::ffi::c_int = 0;
                let mut i: std::ffi::c_int = 0;
                let mut buf: *mut xmlChar = 0 as *mut xmlChar;
                let mut quote: xmlChar = 0 as xmlChar;
                let mut use_0: size_t = 0;
                base_1 = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_int;
                if base_1 < 0 as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
                if (*ctxt).checkIndex > base_1 as std::ffi::c_long {
                    base_1 = (*ctxt).checkIndex as std::ffi::c_int;
                }
                buf = xmlBufContent((*(*(*ctxt).input).buf).buffer as *const xmlBuf);
                use_0 = xmlBufUse((*(*(*ctxt).input).buf).buffer);
                's_1640: loop {
                    if !((base_1 as std::ffi::c_uint as size_t) < use_0) {
                        current_block = 12234353528221127802;
                        break;
                    }
                    if quote as std::ffi::c_int != 0 as std::ffi::c_int {
                        if *buf.offset(base_1 as isize) as std::ffi::c_int
                            == quote as std::ffi::c_int
                        {
                            quote = 0 as xmlChar;
                        }
                    } else {
                        if quote as std::ffi::c_int == 0 as std::ffi::c_int
                            && *buf.offset(base_1 as isize) as std::ffi::c_int == '<' as i32
                        {
                            let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
                            if ((base_1 as std::ffi::c_uint).wrapping_add(4 as std::ffi::c_uint)
                                as size_t)
                                < use_0
                                && *buf.offset((base_1 + 1 as std::ffi::c_int) as isize)
                                    as std::ffi::c_int
                                    == '!' as i32
                                && *buf.offset((base_1 + 2 as std::ffi::c_int) as isize)
                                    as std::ffi::c_int
                                    == '-' as i32
                                && *buf.offset((base_1 + 3 as std::ffi::c_int) as isize)
                                    as std::ffi::c_int
                                    == '-' as i32
                            {
                                while ((base_1 as std::ffi::c_uint)
                                    .wrapping_add(3 as std::ffi::c_uint)
                                    as size_t)
                                    < use_0
                                {
                                    if *buf.offset(base_1 as isize) as std::ffi::c_int == '-' as i32
                                        && *buf.offset((base_1 + 1 as std::ffi::c_int) as isize)
                                            as std::ffi::c_int
                                            == '-' as i32
                                        && *buf.offset((base_1 + 2 as std::ffi::c_int) as isize)
                                            as std::ffi::c_int
                                            == '>' as i32
                                    {
                                        found = 1 as std::ffi::c_int;
                                        base_1 += 2 as std::ffi::c_int;
                                        break;
                                    } else {
                                        base_1 += 1;
                                        base_1;
                                    }
                                }
                                if found == 0 {
                                    current_block = 12234353528221127802;
                                    break;
                                }
                                current_block = 4581448260500745185;
                            } else {
                                current_block = 3583881587047060489;
                            }
                        } else {
                            current_block = 3583881587047060489;
                        }
                        match current_block {
                            4581448260500745185 => {}
                            _ => {
                                if *buf.offset(base_1 as isize) as std::ffi::c_int == '"' as i32 {
                                    quote = '"' as i32 as xmlChar;
                                } else if *buf.offset(base_1 as isize) as std::ffi::c_int
                                    == '\'' as i32
                                {
                                    quote = '\'' as i32 as xmlChar;
                                } else if *buf.offset(base_1 as isize) as std::ffi::c_int
                                    == ']' as i32
                                {
                                    if (base_1 as std::ffi::c_uint)
                                        .wrapping_add(1 as std::ffi::c_uint)
                                        as size_t
                                        >= use_0
                                    {
                                        current_block = 12234353528221127802;
                                        break;
                                    }
                                    if *buf.offset((base_1 + 1 as std::ffi::c_int) as isize)
                                        as std::ffi::c_int
                                        == ']' as i32
                                    {
                                        base_1 += 1;
                                        base_1;
                                    } else {
                                        i = 1 as std::ffi::c_int;
                                        loop {
                                            if !(((base_1 as std::ffi::c_uint)
                                                .wrapping_add(i as std::ffi::c_uint)
                                                as size_t)
                                                < use_0)
                                            {
                                                current_block = 12234353528221127802;
                                                break 's_1640;
                                            }
                                            if *buf.offset((base_1 + i) as isize) as std::ffi::c_int
                                                == '>' as i32
                                            {
                                                current_block = 14410966373322473356;
                                                break 's_1640;
                                            }
                                            if !(*buf.offset((base_1 + i) as isize)
                                                as std::ffi::c_int
                                                == 0x20 as std::ffi::c_int
                                                || 0x9 as std::ffi::c_int
                                                    <= *buf.offset((base_1 + i) as isize)
                                                        as std::ffi::c_int
                                                    && *buf.offset((base_1 + i) as isize)
                                                        as std::ffi::c_int
                                                        <= 0xa as std::ffi::c_int
                                                || *buf.offset((base_1 + i) as isize)
                                                    as std::ffi::c_int
                                                    == 0xd as std::ffi::c_int)
                                            {
                                                break;
                                            }
                                            i += 1;
                                            i;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    base_1 += 1;
                    base_1;
                }
                match current_block {
                    12234353528221127802 => {
                        if quote as std::ffi::c_int == 0 as std::ffi::c_int {
                            (*ctxt).checkIndex = base_1 as std::ffi::c_long;
                        } else {
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                        }
                        current_block = 5619783187953269324;
                        break;
                    }
                    _ => {
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                        xmlParseInternalSubset(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).inSubset = 2 as std::ffi::c_int;
                        if !((*ctxt).sax).is_null()
                            && (*ctxt).disableSAX == 0
                            && ((*(*ctxt).sax).externalSubset).is_some()
                        {
                            ((*(*ctxt).sax).externalSubset).expect("non-null function pointer")(
                                (*ctxt).userData,
                                (*ctxt).intSubName,
                                (*ctxt).extSubSystem,
                                (*ctxt).extSubURI,
                            );
                        }
                        (*ctxt).inSubset = 0 as std::ffi::c_int;
                        xmlCleanSpecialAttr(ctxt);
                        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
                            current_block = 5619783187953269324;
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_PROLOG;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    }
                }
            }
            5 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == COMMENT\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_CONTENT;
            }
            15 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == IGNORE\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_DTD;
            }
            2 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == PI\n\0" as *const u8 as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_CONTENT;
            }
            10 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == ENTITY_DECL\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_DTD;
            }
            11 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == ENTITY_VALUE\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_CONTENT;
            }
            12 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == ATTRIBUTE_VALUE\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_START_TAG;
            }
            13 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == SYSTEM_LITERAL\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_START_TAG;
            }
            16 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"PP: internal error, state == PUBLIC_LITERAL\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                (*ctxt).instate = XML_PARSER_START_TAG;
            }
            _ => {}
        }
    }
    match current_block {
        5619783187953269324 => return ret,
        _ => {
            let mut buffer: [std::ffi::c_char; 150] = [0; 150];
            snprintf(
                buffer.as_mut_ptr(),
                149 as size_t,
                b"Bytes: 0x%02X 0x%02X 0x%02X 0x%02X\n\0" as *const u8 as *const std::ffi::c_char,
                *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int,
                *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int,
                *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int,
                *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int,
            );
            __xmlErrEncoding(
                ctxt,
                XML_ERR_INVALID_CHAR,
                b"Input is not proper UTF-8, indicate encoding !\n%s\0" as *const u8
                    as *const std::ffi::c_char,
                buffer.as_mut_ptr() as *mut xmlChar,
                0 as *const xmlChar,
            );
            return 0 as std::ffi::c_int;
        }
    };
}
#[c2rust::src_loc = "12077:1"]
unsafe extern "C" fn xmlParseCheckTransition(
    mut ctxt: xmlParserCtxtPtr,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() || chunk.is_null() || size < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_START_TAG as std::ffi::c_int {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).progressive == XML_PARSER_COMMENT as std::ffi::c_int {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_CDATA_SECTION as std::ffi::c_int {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).progressive == XML_PARSER_PI as std::ffi::c_int {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_END_TAG as std::ffi::c_int {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).progressive == XML_PARSER_DTD as std::ffi::c_int
        || (*ctxt).instate as std::ffi::c_int == XML_PARSER_DTD as std::ffi::c_int
    {
        if !(memchr(chunk as *const std::ffi::c_void, '>' as i32, size as size_t)).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "12126:1"]
pub unsafe extern "C" fn xmlParseChunk(
    mut ctxt: xmlParserCtxtPtr,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut terminate: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut end_in_lf: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut remain: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut old_avail: size_t = 0 as size_t;
    let mut avail: size_t = 0 as size_t;
    if ctxt.is_null() {
        return XML_ERR_INTERNAL_ERROR as std::ffi::c_int;
    }
    if (*ctxt).errNo != XML_ERR_OK as std::ffi::c_int && (*ctxt).disableSAX == 1 as std::ffi::c_int
    {
        return (*ctxt).errNo;
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_START as std::ffi::c_int {
        xmlDetectSAX2(ctxt);
    }
    if size > 0 as std::ffi::c_int
        && !chunk.is_null()
        && terminate == 0
        && *chunk.offset((size - 1 as std::ffi::c_int) as isize) as std::ffi::c_int == '\r' as i32
    {
        end_in_lf = 1 as std::ffi::c_int;
        size -= 1;
        size;
    }
    loop {
        if size > 0 as std::ffi::c_int
            && !chunk.is_null()
            && !((*ctxt).input).is_null()
            && !((*(*ctxt).input).buf).is_null()
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            let mut base: size_t =
                xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
            let mut cur: size_t = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as size_t;
            let mut res: std::ffi::c_int = 0;
            old_avail = xmlBufUse((*(*(*ctxt).input).buf).buffer);
            if (*ctxt).instate as std::ffi::c_int == XML_PARSER_START as std::ffi::c_int
                && !((*ctxt).input).is_null()
                && !((*(*ctxt).input).buf).is_null()
                && !((*(*(*ctxt).input).buf).encoder).is_null()
            {
                let mut len: std::ffi::c_uint = 45 as std::ffi::c_uint;
                if !(xmlStrcasestr(
                    (*(*(*(*ctxt).input).buf).encoder).name as *mut xmlChar,
                    b"UTF-16\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ))
                .is_null()
                    || !(xmlStrcasestr(
                        (*(*(*(*ctxt).input).buf).encoder).name as *mut xmlChar,
                        b"UTF16\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ))
                    .is_null()
                {
                    len = 90 as std::ffi::c_uint;
                } else if !(xmlStrcasestr(
                    (*(*(*(*ctxt).input).buf).encoder).name as *mut xmlChar,
                    b"UCS-4\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ))
                .is_null()
                    || !(xmlStrcasestr(
                        (*(*(*(*ctxt).input).buf).encoder).name as *mut xmlChar,
                        b"UCS4\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ))
                    .is_null()
                {
                    len = 180 as std::ffi::c_uint;
                }
                if (*(*(*ctxt).input).buf).rawconsumed < len as std::ffi::c_ulong {
                    len = (len as std::ffi::c_ulong)
                        .wrapping_sub((*(*(*ctxt).input).buf).rawconsumed)
                        as std::ffi::c_uint as std::ffi::c_uint;
                }
                if size as std::ffi::c_uint > len {
                    remain = (size as std::ffi::c_uint).wrapping_sub(len) as std::ffi::c_int;
                    size = len as std::ffi::c_int;
                } else {
                    remain = 0 as std::ffi::c_int;
                }
            }
            res = xmlParserInputBufferPush((*(*ctxt).input).buf, size, chunk);
            if res < 0 as std::ffi::c_int {
                (*ctxt).errNo = XML_PARSER_EOF as std::ffi::c_int;
                xmlHaltParser(ctxt);
                return XML_PARSER_EOF as std::ffi::c_int;
            }
            xmlBufSetInputBaseCur((*(*(*ctxt).input).buf).buffer, (*ctxt).input, base, cur);
        } else if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).buf).is_null() {
                let mut in_0: xmlParserInputBufferPtr = (*(*ctxt).input).buf;
                if !((*in_0).encoder).is_null()
                    && !((*in_0).buffer).is_null()
                    && !((*in_0).raw).is_null()
                {
                    let mut nbchars: std::ffi::c_int = 0;
                    let mut base_0: size_t = xmlBufGetInputBase((*in_0).buffer, (*ctxt).input);
                    let mut current: size_t = ((*(*ctxt).input).cur)
                        .offset_from((*(*ctxt).input).base)
                        as std::ffi::c_long as size_t;
                    nbchars = xmlCharEncInput(in_0, terminate);
                    if nbchars < 0 as std::ffi::c_int {
                        (*__xmlGenericError()).expect("non-null function pointer")(
                            *__xmlGenericErrorContext(),
                            b"xmlParseChunk: encoder error\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        xmlHaltParser(ctxt);
                        return XML_ERR_INVALID_ENCODING as std::ffi::c_int;
                    }
                    xmlBufSetInputBaseCur((*in_0).buffer, (*ctxt).input, base_0, current);
                }
            }
        }
        if remain != 0 as std::ffi::c_int {
            xmlParseTryOrFinish(ctxt, 0 as std::ffi::c_int);
        } else {
            if !((*ctxt).input).is_null() && !((*(*ctxt).input).buf).is_null() {
                avail = xmlBufUse((*(*(*ctxt).input).buf).buffer);
            }
            if terminate != 0
                || avail > 10000000 as size_t
                || old_avail == 0 as size_t
                || avail == 0 as size_t
                || xmlParseCheckTransition(
                    ctxt,
                    &*((*(*ctxt).input).base).offset(old_avail as isize) as *const xmlChar
                        as *const std::ffi::c_char,
                    avail.wrapping_sub(old_avail) as std::ffi::c_int,
                ) != 0
            {
                xmlParseTryOrFinish(ctxt, terminate);
            }
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            return (*ctxt).errNo;
        }
        if !((*ctxt).input).is_null()
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
                > 10000000 as std::ffi::c_long
                || ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                    > 10000000 as std::ffi::c_long)
            && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        {
            xmlFatalErr(
                ctxt,
                XML_ERR_INTERNAL_ERROR,
                b"Huge input lookup\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlHaltParser(ctxt);
        }
        if (*ctxt).errNo != XML_ERR_OK as std::ffi::c_int
            && (*ctxt).disableSAX == 1 as std::ffi::c_int
        {
            return (*ctxt).errNo;
        }
        if !(remain != 0 as std::ffi::c_int) {
            break;
        }
        chunk = chunk.offset(size as isize);
        size = remain;
        remain = 0 as std::ffi::c_int;
    }
    if end_in_lf == 1 as std::ffi::c_int
        && !((*ctxt).input).is_null()
        && !((*(*ctxt).input).buf).is_null()
    {
        let mut base_1: size_t = xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
        let mut current_0: size_t =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        xmlParserInputBufferPush(
            (*(*ctxt).input).buf,
            1 as std::ffi::c_int,
            b"\r\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufSetInputBaseCur(
            (*(*(*ctxt).input).buf).buffer,
            (*ctxt).input,
            base_1,
            current_0,
        );
    }
    if terminate != 0 {
        let mut cur_avail: std::ffi::c_int = 0 as std::ffi::c_int;
        if !((*ctxt).input).is_null() {
            if ((*(*ctxt).input).buf).is_null() {
                cur_avail = ((*(*ctxt).input).length as std::ffi::c_long
                    - ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long)
                    as std::ffi::c_int;
            } else {
                cur_avail = (xmlBufUse((*(*(*ctxt).input).buf).buffer))
                    .wrapping_sub(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                        as std::ffi::c_long as size_t)
                    as std::ffi::c_int;
            }
        }
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EPILOG as std::ffi::c_int
        {
            xmlFatalErr(ctxt, XML_ERR_DOCUMENT_END, 0 as *const std::ffi::c_char);
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EPILOG as std::ffi::c_int
            && cur_avail > 0 as std::ffi::c_int
        {
            xmlFatalErr(ctxt, XML_ERR_DOCUMENT_END, 0 as *const std::ffi::c_char);
        }
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
            }
        }
        (*ctxt).instate = XML_PARSER_EOF;
    }
    if (*ctxt).wellFormed == 0 as std::ffi::c_int {
        return (*ctxt).errNo as xmlParserErrors as std::ffi::c_int;
    } else {
        return 0 as std::ffi::c_int;
    };
}
#[no_mangle]
#[c2rust::src_loc = "12331:1"]
pub unsafe extern "C" fn xmlCreatePushParserCtxt(
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut filename: *const std::ffi::c_char,
) -> xmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    if !chunk.is_null() && size >= 4 as std::ffi::c_int {
        enc = xmlDetectCharEncoding(chunk as *const std::ffi::c_uchar, size);
    }
    buf = xmlAllocParserInputBuffer(enc);
    if buf.is_null() {
        return 0 as xmlParserCtxtPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"creating parser: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFreeParserInputBuffer(buf);
        return 0 as xmlParserCtxtPtr;
    }
    (*ctxt).dictNames = 1 as std::ffi::c_int;
    (*ctxt).pushTab = xmlMalloc.expect("non-null function pointer")(
        (((*ctxt).nameMax * 3 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    ) as *mut *mut std::ffi::c_void;
    if ((*ctxt).pushTab).is_null() {
        xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
        xmlFreeParserInputBuffer(buf);
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlParserCtxtPtr;
    }
    if !sax.is_null() {
        if (*ctxt).sax != __xmlDefaultSAXHandler() as xmlSAXHandlerPtr {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            xmlSAXHandler,
        >() as size_t) as xmlSAXHandlerPtr as *mut _xmlSAXHandler;
        if ((*ctxt).sax).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            xmlFreeParserInputBuffer(buf);
            xmlFreeParserCtxt(ctxt);
            return 0 as xmlParserCtxtPtr;
        }
        memset(
            (*ctxt).sax as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlSAXHandler>() as size_t,
        );
        if (*sax).initialized == XML_SAX2_MAGIC {
            memcpy(
                (*ctxt).sax as *mut std::ffi::c_void,
                sax as *const std::ffi::c_void,
                ::core::mem::size_of::<xmlSAXHandler>() as size_t,
            );
        } else {
            memcpy(
                (*ctxt).sax as *mut std::ffi::c_void,
                sax as *const std::ffi::c_void,
                ::core::mem::size_of::<xmlSAXHandlerV1>() as size_t,
            );
        }
        if !user_data.is_null() {
            (*ctxt).userData = user_data;
        }
    }
    if filename.is_null() {
        (*ctxt).directory = 0 as *mut std::ffi::c_char;
    } else {
        (*ctxt).directory = xmlParserGetDirectory(filename);
    }
    inputStream = xmlNewInputStream(ctxt);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt);
        xmlFreeParserInputBuffer(buf);
        return 0 as xmlParserCtxtPtr;
    }
    if filename.is_null() {
        (*inputStream).filename = 0 as *const std::ffi::c_char;
    } else {
        (*inputStream).filename =
            xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
        if ((*inputStream).filename).is_null() {
            xmlFreeParserCtxt(ctxt);
            xmlFreeParserInputBuffer(buf);
            return 0 as xmlParserCtxtPtr;
        }
    }
    (*inputStream).buf = buf;
    xmlBufResetInput((*(*inputStream).buf).buffer, inputStream);
    inputPush(ctxt, inputStream);
    if size == 0 as std::ffi::c_int || chunk.is_null() {
        (*ctxt).charset = XML_CHAR_ENCODING_NONE as std::ffi::c_int;
    } else if !((*ctxt).input).is_null() && !((*(*ctxt).input).buf).is_null() {
        let mut base: size_t = xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
        let mut cur: size_t =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        xmlParserInputBufferPush((*(*ctxt).input).buf, size, chunk);
        xmlBufSetInputBaseCur((*(*(*ctxt).input).buf).buffer, (*ctxt).input, base, cur);
    }
    if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
        xmlSwitchEncoding(ctxt, enc);
    }
    return ctxt;
}
#[c2rust::src_loc = "12444:1"]
unsafe extern "C" fn xmlHaltParser(mut ctxt: xmlParserCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).instate = XML_PARSER_EOF;
    (*ctxt).disableSAX = 1 as std::ffi::c_int;
    while (*ctxt).inputNr > 1 as std::ffi::c_int {
        xmlFreeInputStream(inputPop(ctxt));
    }
    if !((*ctxt).input).is_null() {
        if ((*(*ctxt).input).free).is_some() {
            ((*(*ctxt).input).free).expect("non-null function pointer")(
                (*(*ctxt).input).base as *mut xmlChar,
            );
            (*(*ctxt).input).free = None;
        }
        if !((*(*ctxt).input).buf).is_null() {
            xmlFreeParserInputBuffer((*(*ctxt).input).buf);
            (*(*ctxt).input).buf = 0 as xmlParserInputBufferPtr;
        }
        (*(*ctxt).input).cur = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
        (*(*ctxt).input).length = 0 as std::ffi::c_int;
        (*(*ctxt).input).base = (*(*ctxt).input).cur;
        (*(*ctxt).input).end = (*(*ctxt).input).cur;
    }
}
#[no_mangle]
#[c2rust::src_loc = "12478:1"]
pub unsafe extern "C" fn xmlStopParser(mut ctxt: xmlParserCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    xmlHaltParser(ctxt);
    (*ctxt).errNo = XML_ERR_USER_STOP as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "12500:1"]
pub unsafe extern "C" fn xmlCreateIOParserCtxt(
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut enc: xmlCharEncoding,
) -> xmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if ioread.is_none() {
        return 0 as xmlParserCtxtPtr;
    }
    buf = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, enc);
    if buf.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as xmlParserCtxtPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(buf);
        return 0 as xmlParserCtxtPtr;
    }
    if !sax.is_null() {
        if (*ctxt).sax != __xmlDefaultSAXHandler() as xmlSAXHandlerPtr {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            xmlSAXHandler,
        >() as size_t) as xmlSAXHandlerPtr as *mut _xmlSAXHandler;
        if ((*ctxt).sax).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            xmlFreeParserCtxt(ctxt);
            return 0 as xmlParserCtxtPtr;
        }
        memset(
            (*ctxt).sax as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlSAXHandler>() as size_t,
        );
        if (*sax).initialized == XML_SAX2_MAGIC {
            memcpy(
                (*ctxt).sax as *mut std::ffi::c_void,
                sax as *const std::ffi::c_void,
                ::core::mem::size_of::<xmlSAXHandler>() as size_t,
            );
        } else {
            memcpy(
                (*ctxt).sax as *mut std::ffi::c_void,
                sax as *const std::ffi::c_void,
                ::core::mem::size_of::<xmlSAXHandlerV1>() as size_t,
            );
        }
        if !user_data.is_null() {
            (*ctxt).userData = user_data;
        }
    }
    inputStream = xmlNewIOInputStream(ctxt, buf, enc);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlParserCtxtPtr;
    }
    inputPush(ctxt, inputStream);
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "12571:1"]
pub unsafe extern "C" fn xmlIOParseDTD(
    mut sax: xmlSAXHandlerPtr,
    mut input: xmlParserInputBufferPtr,
    mut enc: xmlCharEncoding,
) -> xmlDtdPtr {
    let mut ret: xmlDtdPtr = 0 as xmlDtdPtr;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut pinput: xmlParserInputPtr = 0 as xmlParserInputPtr;
    let mut start: [xmlChar; 4] = [0; 4];
    if input.is_null() {
        return 0 as xmlDtdPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDtdPtr;
    }
    (*ctxt).options |= XML_PARSE_DTDLOAD as std::ffi::c_int;
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    }
    xmlDetectSAX2(ctxt);
    pinput = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if pinput.is_null() {
        if !sax.is_null() {
            (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        }
        xmlFreeParserInputBuffer(input);
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDtdPtr;
    }
    if xmlPushInput(ctxt, pinput) < 0 as std::ffi::c_int {
        if !sax.is_null() {
            (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        }
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDtdPtr;
    }
    if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
        xmlSwitchEncoding(ctxt, enc);
    }
    (*pinput).filename = 0 as *const std::ffi::c_char;
    (*pinput).line = 1 as std::ffi::c_int;
    (*pinput).col = 1 as std::ffi::c_int;
    (*pinput).base = (*(*ctxt).input).cur;
    (*pinput).cur = (*(*ctxt).input).cur;
    (*pinput).free = None;
    (*ctxt).inSubset = 2 as std::ffi::c_int;
    (*ctxt).myDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    if ((*ctxt).myDoc).is_null() {
        xmlErrMemory(
            ctxt,
            b"New Doc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlDtdPtr;
    }
    (*(*ctxt).myDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    (*(*ctxt).myDoc).extSubset = xmlNewDtd(
        (*ctxt).myDoc,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) as *mut _xmlDtd;
    if enc as std::ffi::c_int == XML_CHAR_ENCODING_NONE as std::ffi::c_int
        && ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
            >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    xmlParseExternalSubset(
        ctxt,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if !((*ctxt).myDoc).is_null() {
        if (*ctxt).wellFormed != 0 {
            ret = (*(*ctxt).myDoc).extSubset as xmlDtdPtr;
            (*(*ctxt).myDoc).extSubset = 0 as *mut _xmlDtd;
            if !ret.is_null() {
                let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                (*ret).doc = 0 as *mut _xmlDoc;
                tmp = (*ret).children as xmlNodePtr;
                while !tmp.is_null() {
                    (*tmp).doc = 0 as *mut _xmlDoc;
                    tmp = (*tmp).next as xmlNodePtr;
                }
            }
        } else {
            ret = 0 as xmlDtdPtr;
        }
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "12702:1"]
pub unsafe extern "C" fn xmlSAXParseDTD(
    mut sax: xmlSAXHandlerPtr,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) -> xmlDtdPtr {
    let mut ret: xmlDtdPtr = 0 as xmlDtdPtr;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputPtr = 0 as xmlParserInputPtr;
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    let mut systemIdCanonic: *mut xmlChar = 0 as *mut xmlChar;
    if ExternalID.is_null() && SystemID.is_null() {
        return 0 as xmlDtdPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        return 0 as xmlDtdPtr;
    }
    (*ctxt).options |= XML_PARSE_DTDLOAD as std::ffi::c_int;
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    }
    systemIdCanonic = xmlCanonicPath(SystemID);
    if !SystemID.is_null() && systemIdCanonic.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDtdPtr;
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).resolveEntity).is_some() {
        input = ((*(*ctxt).sax).resolveEntity).expect("non-null function pointer")(
            (*ctxt).userData,
            ExternalID,
            systemIdCanonic,
        );
    }
    if input.is_null() {
        if !sax.is_null() {
            (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        }
        xmlFreeParserCtxt(ctxt);
        if !systemIdCanonic.is_null() {
            xmlFree.expect("non-null function pointer")(systemIdCanonic as *mut std::ffi::c_void);
        }
        return 0 as xmlDtdPtr;
    }
    if xmlPushInput(ctxt, input) < 0 as std::ffi::c_int {
        if !sax.is_null() {
            (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        }
        xmlFreeParserCtxt(ctxt);
        if !systemIdCanonic.is_null() {
            xmlFree.expect("non-null function pointer")(systemIdCanonic as *mut std::ffi::c_void);
        }
        return 0 as xmlDtdPtr;
    }
    if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
        >= 4 as std::ffi::c_long
    {
        enc = xmlDetectCharEncoding(
            (*(*ctxt).input).cur as *const std::ffi::c_uchar,
            4 as std::ffi::c_int,
        );
        xmlSwitchEncoding(ctxt, enc);
    }
    if ((*input).filename).is_null() {
        (*input).filename = systemIdCanonic as *mut std::ffi::c_char;
    } else {
        xmlFree.expect("non-null function pointer")(systemIdCanonic as *mut std::ffi::c_void);
    }
    (*input).line = 1 as std::ffi::c_int;
    (*input).col = 1 as std::ffi::c_int;
    (*input).base = (*(*ctxt).input).cur;
    (*input).cur = (*(*ctxt).input).cur;
    (*input).free = None;
    (*ctxt).inSubset = 2 as std::ffi::c_int;
    (*ctxt).myDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    if ((*ctxt).myDoc).is_null() {
        xmlErrMemory(
            ctxt,
            b"New Doc failed\0" as *const u8 as *const std::ffi::c_char,
        );
        if !sax.is_null() {
            (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        }
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDtdPtr;
    }
    (*(*ctxt).myDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    (*(*ctxt).myDoc).extSubset = xmlNewDtd(
        (*ctxt).myDoc,
        b"none\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ExternalID,
        SystemID,
    ) as *mut _xmlDtd;
    xmlParseExternalSubset(ctxt, ExternalID, SystemID);
    if !((*ctxt).myDoc).is_null() {
        if (*ctxt).wellFormed != 0 {
            ret = (*(*ctxt).myDoc).extSubset as xmlDtdPtr;
            (*(*ctxt).myDoc).extSubset = 0 as *mut _xmlDtd;
            if !ret.is_null() {
                let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                (*ret).doc = 0 as *mut _xmlDoc;
                tmp = (*ret).children as xmlNodePtr;
                while !tmp.is_null() {
                    (*tmp).doc = 0 as *mut _xmlDoc;
                    tmp = (*tmp).next as xmlNodePtr;
                }
            }
        } else {
            ret = 0 as xmlDtdPtr;
        }
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "12833:1"]
pub unsafe extern "C" fn xmlParseDTD(
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) -> xmlDtdPtr {
    return xmlSAXParseDTD(0 as xmlSAXHandlerPtr, ExternalID, SystemID);
}
#[no_mangle]
#[c2rust::src_loc = "12862:1"]
pub unsafe extern "C" fn xmlParseCtxtExternalEntity(
    mut ctx: xmlParserCtxtPtr,
    mut URL: *const xmlChar,
    mut ID: *const xmlChar,
    mut lst: *mut xmlNodePtr,
) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut newDoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut newRoot: xmlNodePtr = 0 as *mut xmlNode;
    let mut oldsax: xmlSAXHandlerPtr = 0 as xmlSAXHandlerPtr;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut start: [xmlChar; 4] = [0; 4];
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    if ctx.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctx).depth > 40 as std::ffi::c_int
        && (*ctx).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        || (*ctx).depth > 1024 as std::ffi::c_int
    {
        return XML_ERR_ENTITY_LOOP as std::ffi::c_int;
    }
    if !lst.is_null() {
        *lst = 0 as xmlNodePtr;
    }
    if URL.is_null() && ID.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctx).myDoc).is_null() {
        return -(1 as std::ffi::c_int);
    }
    ctxt = xmlCreateEntityParserCtxtInternal(URL, ID, 0 as *const xmlChar, ctx);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    oldsax = (*ctxt).sax as xmlSAXHandlerPtr;
    (*ctxt).sax = (*ctx).sax;
    xmlDetectSAX2(ctxt);
    newDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    if newDoc.is_null() {
        xmlFreeParserCtxt(ctxt);
        return -(1 as std::ffi::c_int);
    }
    (*newDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    if !((*(*ctx).myDoc).dict).is_null() {
        (*newDoc).dict = (*(*ctx).myDoc).dict;
        xmlDictReference((*newDoc).dict as xmlDictPtr);
    }
    if !((*ctx).myDoc).is_null() {
        (*newDoc).intSubset = (*(*ctx).myDoc).intSubset;
        (*newDoc).extSubset = (*(*ctx).myDoc).extSubset;
    }
    if !((*(*ctx).myDoc).URL).is_null() {
        (*newDoc).URL = xmlStrdup((*(*ctx).myDoc).URL);
    }
    newRoot = xmlNewDocNode(
        newDoc,
        0 as xmlNsPtr,
        b"pseudoroot\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        0 as *const xmlChar,
    );
    if newRoot.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
        xmlFreeParserCtxt(ctxt);
        (*newDoc).intSubset = 0 as *mut _xmlDtd;
        (*newDoc).extSubset = 0 as *mut _xmlDtd;
        xmlFreeDoc(newDoc);
        return -(1 as std::ffi::c_int);
    }
    xmlAddChild(newDoc as xmlNodePtr, newRoot);
    nodePush(ctxt, (*newDoc).children as xmlNodePtr);
    if ((*ctx).myDoc).is_null() {
        (*ctxt).myDoc = newDoc;
    } else {
        (*ctxt).myDoc = (*ctx).myDoc;
        (*(*newDoc).children).doc = (*ctx).myDoc as *mut _xmlDoc;
    }
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
        >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0xa as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0xd as std::ffi::c_int)
    {
        xmlParseTextDecl(ctxt);
        if xmlStrEqual(
            (*ctx).version,
            b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
            && xmlStrEqual(
                (*(*ctxt).input).version,
                b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_VERSION_MISMATCH,
                b"Version mismatch between document and entity\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
    }
    if (*ctx).userData == ctx as *mut std::ffi::c_void {
        (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    } else {
        (*ctxt).userData = (*ctx).userData;
    }
    (*ctxt).instate = XML_PARSER_CONTENT;
    (*ctxt).validate = (*ctx).validate;
    (*ctxt).valid = (*ctx).valid;
    (*ctxt).loadsubset = (*ctx).loadsubset;
    (*ctxt).depth = (*ctx).depth + 1 as std::ffi::c_int;
    (*ctxt).replaceEntities = (*ctx).replaceEntities;
    if (*ctxt).validate != 0 {
        (*ctxt).vctxt.error = (*ctx).vctxt.error;
        (*ctxt).vctxt.warning = (*ctx).vctxt.warning;
    } else {
        (*ctxt).vctxt.error = None;
        (*ctxt).vctxt.warning = None;
    }
    (*ctxt).vctxt.nodeTab = 0 as *mut xmlNodePtr;
    (*ctxt).vctxt.nodeNr = 0 as std::ffi::c_int;
    (*ctxt).vctxt.nodeMax = 0 as std::ffi::c_int;
    (*ctxt).vctxt.node = 0 as xmlNodePtr;
    if !((*ctxt).dict).is_null() {
        xmlDictFree((*ctxt).dict);
    }
    (*ctxt).dict = (*ctx).dict;
    (*ctxt).str_xml = xmlDictLookup(
        (*ctxt).dict,
        b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        3 as std::ffi::c_int,
    );
    (*ctxt).str_xmlns = xmlDictLookup(
        (*ctxt).dict,
        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        5 as std::ffi::c_int,
    );
    (*ctxt).str_xml_ns = xmlDictLookup(
        (*ctxt).dict,
        b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        36 as std::ffi::c_int,
    );
    (*ctxt).dictNames = (*ctx).dictNames;
    (*ctxt).attsDefault = (*ctx).attsDefault;
    (*ctxt).attsSpecial = (*ctx).attsSpecial;
    (*ctxt).linenumbers = (*ctx).linenumbers;
    xmlParseContent(ctxt);
    (*ctx).validate = (*ctxt).validate;
    (*ctx).valid = (*ctxt).valid;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if (*ctxt).node != (*newDoc).children {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).wellFormed == 0 {
        if (*ctxt).errNo == 0 as std::ffi::c_int {
            ret = 1 as std::ffi::c_int;
        } else {
            ret = (*ctxt).errNo;
        }
    } else {
        if !lst.is_null() {
            let mut cur: xmlNodePtr = 0 as *mut xmlNode;
            cur = (*(*newDoc).children).children as xmlNodePtr;
            *lst = cur;
            while !cur.is_null() {
                (*cur).parent = 0 as *mut _xmlNode;
                cur = (*cur).next as xmlNodePtr;
            }
            (*(*newDoc).children).children = 0 as *mut _xmlNode;
        }
        ret = 0 as std::ffi::c_int;
    }
    (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
    (*ctxt).dict = 0 as xmlDictPtr;
    (*ctxt).attsDefault = 0 as xmlHashTablePtr;
    (*ctxt).attsSpecial = 0 as xmlHashTablePtr;
    xmlFreeParserCtxt(ctxt);
    (*newDoc).intSubset = 0 as *mut _xmlDtd;
    (*newDoc).extSubset = 0 as *mut _xmlDtd;
    xmlFreeDoc(newDoc);
    return ret;
}
#[c2rust::src_loc = "13067:1"]
unsafe extern "C" fn xmlParseExternalEntityPrivate(
    mut doc: xmlDocPtr,
    mut oldctxt: xmlParserCtxtPtr,
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut depth: std::ffi::c_int,
    mut URL: *const xmlChar,
    mut ID: *const xmlChar,
    mut list: *mut xmlNodePtr,
) -> xmlParserErrors {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut newDoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut newRoot: xmlNodePtr = 0 as *mut xmlNode;
    let mut oldsax: xmlSAXHandlerPtr = 0 as xmlSAXHandlerPtr;
    let mut ret: xmlParserErrors = XML_ERR_OK;
    let mut start: [xmlChar; 4] = [0; 4];
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    if depth > 40 as std::ffi::c_int
        && (oldctxt.is_null()
            || (*oldctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int)
        || depth > 1024 as std::ffi::c_int
    {
        return XML_ERR_ENTITY_LOOP;
    }
    if !list.is_null() {
        *list = 0 as xmlNodePtr;
    }
    if URL.is_null() && ID.is_null() {
        return XML_ERR_INTERNAL_ERROR;
    }
    if doc.is_null() {
        return XML_ERR_INTERNAL_ERROR;
    }
    ctxt = xmlCreateEntityParserCtxtInternal(URL, ID, 0 as *const xmlChar, oldctxt);
    if ctxt.is_null() {
        return XML_WAR_UNDECLARED_ENTITY;
    }
    (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    if !oldctxt.is_null() {
        (*ctxt)._private = (*oldctxt)._private;
        (*ctxt).loadsubset = (*oldctxt).loadsubset;
        (*ctxt).validate = (*oldctxt).validate;
        (*ctxt).external = (*oldctxt).external;
        (*ctxt).record_info = (*oldctxt).record_info;
        (*ctxt).node_seq.maximum = (*oldctxt).node_seq.maximum;
        (*ctxt).node_seq.length = (*oldctxt).node_seq.length;
        (*ctxt).node_seq.buffer = (*oldctxt).node_seq.buffer;
    } else {
        (*ctxt)._private = 0 as *mut std::ffi::c_void;
        (*ctxt).validate = 0 as std::ffi::c_int;
        (*ctxt).external = 2 as std::ffi::c_int;
        (*ctxt).loadsubset = 0 as std::ffi::c_int;
    }
    if !sax.is_null() {
        oldsax = (*ctxt).sax as xmlSAXHandlerPtr;
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        if !user_data.is_null() {
            (*ctxt).userData = user_data;
        }
    }
    xmlDetectSAX2(ctxt);
    newDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    if newDoc.is_null() {
        (*ctxt).node_seq.maximum = 0 as std::ffi::c_ulong;
        (*ctxt).node_seq.length = 0 as std::ffi::c_ulong;
        (*ctxt).node_seq.buffer = 0 as *mut xmlParserNodeInfo;
        xmlFreeParserCtxt(ctxt);
        return XML_ERR_INTERNAL_ERROR;
    }
    (*newDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    (*newDoc).intSubset = (*doc).intSubset;
    (*newDoc).extSubset = (*doc).extSubset;
    (*newDoc).dict = (*doc).dict;
    xmlDictReference((*newDoc).dict as xmlDictPtr);
    if !((*doc).URL).is_null() {
        (*newDoc).URL = xmlStrdup((*doc).URL);
    }
    newRoot = xmlNewDocNode(
        newDoc,
        0 as xmlNsPtr,
        b"pseudoroot\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        0 as *const xmlChar,
    );
    if newRoot.is_null() {
        if !sax.is_null() {
            (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
        }
        (*ctxt).node_seq.maximum = 0 as std::ffi::c_ulong;
        (*ctxt).node_seq.length = 0 as std::ffi::c_ulong;
        (*ctxt).node_seq.buffer = 0 as *mut xmlParserNodeInfo;
        xmlFreeParserCtxt(ctxt);
        (*newDoc).intSubset = 0 as *mut _xmlDtd;
        (*newDoc).extSubset = 0 as *mut _xmlDtd;
        xmlFreeDoc(newDoc);
        return XML_ERR_INTERNAL_ERROR;
    }
    xmlAddChild(newDoc as xmlNodePtr, newRoot);
    nodePush(ctxt, (*newDoc).children as xmlNodePtr);
    (*ctxt).myDoc = doc;
    (*newRoot).doc = doc as *mut _xmlDoc;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlGROW(ctxt);
    }
    if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
        >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = *(*(*ctxt).input).cur;
        start[1 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
        start[2 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        start[3 as std::ffi::c_int as usize] =
            *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        enc = xmlDetectCharEncoding(start.as_mut_ptr(), 4 as std::ffi::c_int);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
            xmlSwitchEncoding(ctxt, enc);
        }
    }
    if *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(0 as std::ffi::c_int as isize)
        as std::ffi::c_int
        == '<' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(1 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == '?' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(2 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'x' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(3 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'm' as i32
        && *((*(*ctxt).input).cur as *mut std::ffi::c_uchar).offset(4 as std::ffi::c_int as isize)
            as std::ffi::c_int
            == 'l' as i32
        && (*((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0xa as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0xd as std::ffi::c_int)
    {
        xmlParseTextDecl(ctxt);
    }
    (*ctxt).instate = XML_PARSER_CONTENT;
    (*ctxt).depth = depth;
    xmlParseContent(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if (*ctxt).node != (*newDoc).children {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).wellFormed == 0 {
        if (*ctxt).errNo == 0 as std::ffi::c_int {
            ret = XML_ERR_INTERNAL_ERROR;
        } else {
            ret = (*ctxt).errNo as xmlParserErrors;
        }
    } else {
        if !list.is_null() {
            let mut cur: xmlNodePtr = 0 as *mut xmlNode;
            cur = (*(*newDoc).children).children as xmlNodePtr;
            *list = cur;
            while !cur.is_null() {
                (*cur).parent = 0 as *mut _xmlNode;
                cur = (*cur).next as xmlNodePtr;
            }
            (*(*newDoc).children).children = 0 as *mut _xmlNode;
        }
        ret = XML_ERR_OK;
    }
    if !oldctxt.is_null() {
        (*oldctxt).nbentities = ((*oldctxt).nbentities).wrapping_add((*ctxt).nbentities);
    }
    if !((*ctxt).input).is_null() && !oldctxt.is_null() {
        (*oldctxt).sizeentities = ((*oldctxt).sizeentities).wrapping_add((*(*ctxt).input).consumed);
        (*oldctxt).sizeentities = ((*oldctxt).sizeentities)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
    }
    if !oldctxt.is_null() && (*ctxt).lastError.code != XML_ERR_OK as std::ffi::c_int {
        xmlCopyError(&mut (*ctxt).lastError, &mut (*oldctxt).lastError);
    }
    if !sax.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
    }
    if !oldctxt.is_null() {
        (*oldctxt).node_seq.maximum = (*ctxt).node_seq.maximum;
        (*oldctxt).node_seq.length = (*ctxt).node_seq.length;
        (*oldctxt).node_seq.buffer = (*ctxt).node_seq.buffer;
    }
    (*ctxt).node_seq.maximum = 0 as std::ffi::c_ulong;
    (*ctxt).node_seq.length = 0 as std::ffi::c_ulong;
    (*ctxt).node_seq.buffer = 0 as *mut xmlParserNodeInfo;
    xmlFreeParserCtxt(ctxt);
    (*newDoc).intSubset = 0 as *mut _xmlDtd;
    (*newDoc).extSubset = 0 as *mut _xmlDtd;
    xmlFreeDoc(newDoc);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "13279:1"]
pub unsafe extern "C" fn xmlParseExternalEntity(
    mut doc: xmlDocPtr,
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut depth: std::ffi::c_int,
    mut URL: *const xmlChar,
    mut ID: *const xmlChar,
    mut lst: *mut xmlNodePtr,
) -> std::ffi::c_int {
    return xmlParseExternalEntityPrivate(
        doc,
        0 as xmlParserCtxtPtr,
        sax,
        user_data,
        depth,
        URL,
        ID,
        lst,
    ) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "13306:1"]
pub unsafe extern "C" fn xmlParseBalancedChunkMemory(
    mut doc: xmlDocPtr,
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut depth: std::ffi::c_int,
    mut string: *const xmlChar,
    mut lst: *mut xmlNodePtr,
) -> std::ffi::c_int {
    return xmlParseBalancedChunkMemoryRecover(
        doc,
        sax,
        user_data,
        depth,
        string,
        lst,
        0 as std::ffi::c_int,
    );
}
#[c2rust::src_loc = "13335:1"]
unsafe extern "C" fn xmlParseBalancedChunkMemoryInternal(
    mut oldctxt: xmlParserCtxtPtr,
    mut string: *const xmlChar,
    mut user_data: *mut std::ffi::c_void,
    mut lst: *mut xmlNodePtr,
) -> xmlParserErrors {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut newDoc: xmlDocPtr = 0 as xmlDocPtr;
    let mut newRoot: xmlNodePtr = 0 as *mut xmlNode;
    let mut oldsax: xmlSAXHandlerPtr = 0 as xmlSAXHandlerPtr;
    let mut content: xmlNodePtr = 0 as xmlNodePtr;
    let mut last: xmlNodePtr = 0 as xmlNodePtr;
    let mut size: std::ffi::c_int = 0;
    let mut ret: xmlParserErrors = XML_ERR_OK;
    let mut i: std::ffi::c_int = 0;
    if (*oldctxt).depth > 40 as std::ffi::c_int
        && (*oldctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
        || (*oldctxt).depth > 1024 as std::ffi::c_int
    {
        return XML_ERR_ENTITY_LOOP;
    }
    if !lst.is_null() {
        *lst = 0 as xmlNodePtr;
    }
    if string.is_null() {
        return XML_ERR_INTERNAL_ERROR;
    }
    size = xmlStrlen(string);
    ctxt = xmlCreateMemoryParserCtxt(string as *mut std::ffi::c_char, size);
    if ctxt.is_null() {
        return XML_WAR_UNDECLARED_ENTITY;
    }
    if !user_data.is_null() {
        (*ctxt).userData = user_data;
    } else {
        (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    }
    if !((*ctxt).dict).is_null() {
        xmlDictFree((*ctxt).dict);
    }
    (*ctxt).dict = (*oldctxt).dict;
    (*ctxt).input_id = (*oldctxt).input_id + 1 as std::ffi::c_int;
    (*ctxt).str_xml = xmlDictLookup(
        (*ctxt).dict,
        b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        3 as std::ffi::c_int,
    );
    (*ctxt).str_xmlns = xmlDictLookup(
        (*ctxt).dict,
        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        5 as std::ffi::c_int,
    );
    (*ctxt).str_xml_ns = xmlDictLookup(
        (*ctxt).dict,
        b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        36 as std::ffi::c_int,
    );
    i = 0 as std::ffi::c_int;
    while i < (*oldctxt).nsNr {
        nsPush(
            ctxt,
            *((*oldctxt).nsTab).offset(i as isize),
            *((*oldctxt).nsTab).offset((i + 1 as std::ffi::c_int) as isize),
        );
        i += 2 as std::ffi::c_int;
    }
    oldsax = (*ctxt).sax as xmlSAXHandlerPtr;
    (*ctxt).sax = (*oldctxt).sax;
    xmlDetectSAX2(ctxt);
    (*ctxt).replaceEntities = (*oldctxt).replaceEntities;
    (*ctxt).options = (*oldctxt).options;
    (*ctxt)._private = (*oldctxt)._private;
    if ((*oldctxt).myDoc).is_null() {
        newDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        if newDoc.is_null() {
            (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
            (*ctxt).dict = 0 as xmlDictPtr;
            xmlFreeParserCtxt(ctxt);
            return XML_ERR_INTERNAL_ERROR;
        }
        (*newDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
        (*newDoc).dict = (*ctxt).dict as *mut _xmlDict;
        xmlDictReference((*newDoc).dict as xmlDictPtr);
        (*ctxt).myDoc = newDoc;
    } else {
        (*ctxt).myDoc = (*oldctxt).myDoc;
        content = (*(*ctxt).myDoc).children as xmlNodePtr;
        last = (*(*ctxt).myDoc).last as xmlNodePtr;
    }
    newRoot = xmlNewDocNode(
        (*ctxt).myDoc,
        0 as xmlNsPtr,
        b"pseudoroot\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        0 as *const xmlChar,
    );
    if newRoot.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
        (*ctxt).dict = 0 as xmlDictPtr;
        xmlFreeParserCtxt(ctxt);
        if !newDoc.is_null() {
            xmlFreeDoc(newDoc);
        }
        return XML_ERR_INTERNAL_ERROR;
    }
    (*(*ctxt).myDoc).children = 0 as *mut _xmlNode;
    (*(*ctxt).myDoc).last = 0 as *mut _xmlNode;
    xmlAddChild((*ctxt).myDoc as xmlNodePtr, newRoot);
    nodePush(ctxt, (*(*ctxt).myDoc).children as xmlNodePtr);
    (*ctxt).instate = XML_PARSER_CONTENT;
    (*ctxt).depth = (*oldctxt).depth + 1 as std::ffi::c_int;
    (*ctxt).validate = 0 as std::ffi::c_int;
    (*ctxt).loadsubset = (*oldctxt).loadsubset;
    if (*oldctxt).validate != 0 || (*oldctxt).replaceEntities != 0 as std::ffi::c_int {
        (*ctxt).loadsubset |= XML_SKIP_IDS;
    }
    (*ctxt).dictNames = (*oldctxt).dictNames;
    (*ctxt).attsDefault = (*oldctxt).attsDefault;
    (*ctxt).attsSpecial = (*oldctxt).attsSpecial;
    xmlParseContent(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if (*ctxt).node != (*(*ctxt).myDoc).children {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).wellFormed == 0 {
        if (*ctxt).errNo == 0 as std::ffi::c_int {
            ret = XML_ERR_INTERNAL_ERROR;
        } else {
            ret = (*ctxt).errNo as xmlParserErrors;
        }
    } else {
        ret = XML_ERR_OK;
    }
    if !lst.is_null()
        && ret as std::ffi::c_uint == XML_ERR_OK as std::ffi::c_int as std::ffi::c_uint
    {
        let mut cur: xmlNodePtr = 0 as *mut xmlNode;
        cur = (*(*(*ctxt).myDoc).children).children as xmlNodePtr;
        *lst = cur;
        while !cur.is_null() {
            if (*oldctxt).validate != 0
                && (*oldctxt).wellFormed != 0
                && !((*oldctxt).myDoc).is_null()
                && !((*(*oldctxt).myDoc).intSubset).is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                (*oldctxt).valid &=
                    xmlValidateElement(&mut (*oldctxt).vctxt, (*oldctxt).myDoc, cur);
            }
            (*cur).parent = 0 as *mut _xmlNode;
            cur = (*cur).next as xmlNodePtr;
        }
        (*(*(*ctxt).myDoc).children).children = 0 as *mut _xmlNode;
    }
    if !((*ctxt).myDoc).is_null() {
        xmlFreeNode((*(*ctxt).myDoc).children as xmlNodePtr);
        (*(*ctxt).myDoc).children = content as *mut _xmlNode;
        (*(*ctxt).myDoc).last = last as *mut _xmlNode;
    }
    if !oldctxt.is_null() {
        (*oldctxt).nbentities = ((*oldctxt).nbentities).wrapping_add((*ctxt).nbentities);
    }
    if (*ctxt).lastError.code != XML_ERR_OK as std::ffi::c_int {
        xmlCopyError(&mut (*ctxt).lastError, &mut (*oldctxt).lastError);
    }
    (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
    (*ctxt).dict = 0 as xmlDictPtr;
    (*ctxt).attsDefault = 0 as xmlHashTablePtr;
    (*ctxt).attsSpecial = 0 as xmlHashTablePtr;
    xmlFreeParserCtxt(ctxt);
    if !newDoc.is_null() {
        xmlFreeDoc(newDoc);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "13528:1"]
pub unsafe extern "C" fn xmlParseInNodeContext(
    mut node: xmlNodePtr,
    mut data: *const std::ffi::c_char,
    mut datalen: std::ffi::c_int,
    mut options: std::ffi::c_int,
    mut lst: *mut xmlNodePtr,
) -> xmlParserErrors {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut doc: xmlDocPtr = 0 as xmlDocPtr;
    let mut fake: xmlNodePtr = 0 as *mut xmlNode;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut nsnr: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: xmlParserErrors = XML_ERR_OK;
    if lst.is_null() || node.is_null() || data.is_null() || datalen < 0 as std::ffi::c_int {
        return XML_ERR_INTERNAL_ERROR;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 | 7 | 8 | 9 | 13 => {}
        _ => return XML_ERR_INTERNAL_ERROR,
    }
    while !node.is_null()
        && (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        node = (*node).parent as xmlNodePtr;
    }
    if node.is_null() {
        return XML_ERR_INTERNAL_ERROR;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        doc = (*node).doc as xmlDocPtr;
    } else {
        doc = node as xmlDocPtr;
    }
    if doc.is_null() {
        return XML_ERR_INTERNAL_ERROR;
    }
    if (*doc).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        ctxt = xmlCreateMemoryParserCtxt(data as *mut std::ffi::c_char, datalen);
    } else if (*doc).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        ctxt =
            htmlCreateMemoryParserCtxt(data as *mut std::ffi::c_char, datalen) as xmlParserCtxtPtr;
        options |= HTML_PARSE_NOIMPLIED as std::ffi::c_int;
    } else {
        return XML_ERR_INTERNAL_ERROR;
    }
    if ctxt.is_null() {
        return XML_ERR_NO_MEMORY;
    }
    if !((*doc).dict).is_null() {
        if !((*ctxt).dict).is_null() {
            xmlDictFree((*ctxt).dict);
        }
        (*ctxt).dict = (*doc).dict as xmlDictPtr;
    } else {
        options |= XML_PARSE_NODICT as std::ffi::c_int;
    }
    if !((*doc).encoding).is_null() {
        let mut hdlr: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        if !((*ctxt).encoding).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*ctxt).encoding = xmlStrdup((*doc).encoding);
        hdlr = xmlFindCharEncodingHandler((*doc).encoding as *const std::ffi::c_char);
        if !hdlr.is_null() {
            xmlSwitchToEncoding(ctxt, hdlr);
        } else {
            return XML_ERR_UNSUPPORTED_ENCODING;
        }
    }
    xmlCtxtUseOptionsInternal(ctxt, options, 0 as *const std::ffi::c_char);
    xmlDetectSAX2(ctxt);
    (*ctxt).myDoc = doc;
    (*ctxt).input_id = 2 as std::ffi::c_int;
    (*ctxt).instate = XML_PARSER_CONTENT;
    fake = xmlNewComment(0 as *const xmlChar);
    if fake.is_null() {
        xmlFreeParserCtxt(ctxt);
        return XML_ERR_NO_MEMORY;
    }
    xmlAddChild(node, fake);
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        nodePush(ctxt, node);
        cur = node;
        while !cur.is_null()
            && (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ns: xmlNsPtr = (*cur).nsDef as xmlNsPtr;
            let mut iprefix: *const xmlChar = 0 as *const xmlChar;
            let mut ihref: *const xmlChar = 0 as *const xmlChar;
            while !ns.is_null() {
                if !((*ctxt).dict).is_null() {
                    iprefix = xmlDictLookup((*ctxt).dict, (*ns).prefix, -(1 as std::ffi::c_int));
                    ihref = xmlDictLookup((*ctxt).dict, (*ns).href, -(1 as std::ffi::c_int));
                } else {
                    iprefix = (*ns).prefix;
                    ihref = (*ns).href;
                }
                if (xmlGetNamespace(ctxt, iprefix)).is_null() {
                    nsPush(ctxt, iprefix, ihref);
                    nsnr += 1;
                    nsnr;
                }
                ns = (*ns).next as xmlNsPtr;
            }
            cur = (*cur).parent as xmlNodePtr;
        }
    }
    if (*ctxt).validate != 0 || (*ctxt).replaceEntities != 0 as std::ffi::c_int {
        (*ctxt).loadsubset |= XML_SKIP_IDS;
    }
    if (*doc).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        __htmlParseContent(ctxt as *mut std::ffi::c_void);
    } else {
        xmlParseContent(ctxt);
    }
    nsPop(ctxt, nsnr);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if !((*ctxt).node).is_null() && (*ctxt).node != node {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
    }
    if (*ctxt).wellFormed == 0 {
        if (*ctxt).errNo == 0 as std::ffi::c_int {
            ret = XML_ERR_INTERNAL_ERROR;
        } else {
            ret = (*ctxt).errNo as xmlParserErrors;
        }
    } else {
        ret = XML_ERR_OK;
    }
    cur = (*fake).next as xmlNodePtr;
    (*fake).next = 0 as *mut _xmlNode;
    (*node).last = fake as *mut _xmlNode;
    if !cur.is_null() {
        (*cur).prev = 0 as *mut _xmlNode;
    }
    *lst = cur;
    while !cur.is_null() {
        (*cur).parent = 0 as *mut _xmlNode;
        cur = (*cur).next as xmlNodePtr;
    }
    xmlUnlinkNode(fake);
    xmlFreeNode(fake);
    if ret as std::ffi::c_uint != XML_ERR_OK as std::ffi::c_int as std::ffi::c_uint {
        xmlFreeNodeList(*lst);
        *lst = 0 as xmlNodePtr;
    }
    if !((*doc).dict).is_null() {
        (*ctxt).dict = 0 as xmlDictPtr;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "13763:1"]
pub unsafe extern "C" fn xmlParseBalancedChunkMemoryRecover(
    mut doc: xmlDocPtr,
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut depth: std::ffi::c_int,
    mut string: *const xmlChar,
    mut lst: *mut xmlNodePtr,
    mut recover: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut newDoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut oldsax: xmlSAXHandlerPtr = 0 as xmlSAXHandlerPtr;
    let mut content: xmlNodePtr = 0 as *mut xmlNode;
    let mut newRoot: xmlNodePtr = 0 as *mut xmlNode;
    let mut size: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if depth > 40 as std::ffi::c_int {
        return XML_ERR_ENTITY_LOOP as std::ffi::c_int;
    }
    if !lst.is_null() {
        *lst = 0 as xmlNodePtr;
    }
    if string.is_null() {
        return -(1 as std::ffi::c_int);
    }
    size = xmlStrlen(string);
    ctxt = xmlCreateMemoryParserCtxt(string as *mut std::ffi::c_char, size);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    if !sax.is_null() {
        oldsax = (*ctxt).sax as xmlSAXHandlerPtr;
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        if !user_data.is_null() {
            (*ctxt).userData = user_data;
        }
    }
    newDoc = xmlNewDoc(b"1.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    if newDoc.is_null() {
        xmlFreeParserCtxt(ctxt);
        return -(1 as std::ffi::c_int);
    }
    (*newDoc).properties = XML_DOC_INTERNAL as std::ffi::c_int;
    if !doc.is_null() && !((*doc).dict).is_null() {
        xmlDictFree((*ctxt).dict);
        (*ctxt).dict = (*doc).dict as xmlDictPtr;
        xmlDictReference((*ctxt).dict);
        (*ctxt).str_xml = xmlDictLookup(
            (*ctxt).dict,
            b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            3 as std::ffi::c_int,
        );
        (*ctxt).str_xmlns = xmlDictLookup(
            (*ctxt).dict,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            5 as std::ffi::c_int,
        );
        (*ctxt).str_xml_ns = xmlDictLookup(
            (*ctxt).dict,
            b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
                as *const xmlChar,
            36 as std::ffi::c_int,
        );
        (*ctxt).dictNames = 1 as std::ffi::c_int;
    } else {
        xmlCtxtUseOptionsInternal(
            ctxt,
            XML_PARSE_NODICT as std::ffi::c_int,
            0 as *const std::ffi::c_char,
        );
    }
    if !doc.is_null() {
        (*newDoc).intSubset = (*doc).intSubset;
        (*newDoc).extSubset = (*doc).extSubset;
    }
    newRoot = xmlNewDocNode(
        newDoc,
        0 as xmlNsPtr,
        b"pseudoroot\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        0 as *const xmlChar,
    );
    if newRoot.is_null() {
        if !sax.is_null() {
            (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
        }
        xmlFreeParserCtxt(ctxt);
        (*newDoc).intSubset = 0 as *mut _xmlDtd;
        (*newDoc).extSubset = 0 as *mut _xmlDtd;
        xmlFreeDoc(newDoc);
        return -(1 as std::ffi::c_int);
    }
    xmlAddChild(newDoc as xmlNodePtr, newRoot);
    nodePush(ctxt, newRoot);
    if doc.is_null() {
        (*ctxt).myDoc = newDoc;
    } else {
        (*ctxt).myDoc = newDoc;
        (*(*newDoc).children).doc = doc as *mut _xmlDoc;
        xmlSearchNsByHref(
            doc,
            doc as xmlNodePtr,
            b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
                as *const xmlChar,
        );
        (*newDoc).oldNs = (*doc).oldNs;
    }
    (*ctxt).instate = XML_PARSER_CONTENT;
    (*ctxt).input_id = 2 as std::ffi::c_int;
    (*ctxt).depth = depth;
    (*ctxt).validate = 0 as std::ffi::c_int;
    (*ctxt).loadsubset = 0 as std::ffi::c_int;
    xmlDetectSAX2(ctxt);
    if !doc.is_null() {
        content = (*doc).children as xmlNodePtr;
        (*doc).children = 0 as *mut _xmlNode;
        xmlParseContent(ctxt);
        (*doc).children = content as *mut _xmlNode;
    } else {
        xmlParseContent(ctxt);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '/' as i32
    {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    } else if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlFatalErr(ctxt, XML_ERR_EXTRA_CONTENT, 0 as *const std::ffi::c_char);
    }
    if (*ctxt).node != (*newDoc).children {
        xmlFatalErr(
            ctxt,
            XML_ERR_NOT_WELL_BALANCED,
            0 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).wellFormed == 0 {
        if (*ctxt).errNo == 0 as std::ffi::c_int {
            ret = 1 as std::ffi::c_int;
        } else {
            ret = (*ctxt).errNo;
        }
    } else {
        ret = 0 as std::ffi::c_int;
    }
    if !lst.is_null() && (ret == 0 as std::ffi::c_int || recover == 1 as std::ffi::c_int) {
        let mut cur: xmlNodePtr = 0 as *mut xmlNode;
        cur = (*(*newDoc).children).children as xmlNodePtr;
        *lst = cur;
        while !cur.is_null() {
            xmlSetTreeDoc(cur, doc);
            (*cur).parent = 0 as *mut _xmlNode;
            cur = (*cur).next as xmlNodePtr;
        }
        (*(*newDoc).children).children = 0 as *mut _xmlNode;
    }
    if !sax.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    (*newDoc).intSubset = 0 as *mut _xmlDtd;
    (*newDoc).extSubset = 0 as *mut _xmlDtd;
    (*newDoc).oldNs = 0 as *mut _xmlNs;
    xmlFreeDoc(newDoc);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "13919:1"]
pub unsafe extern "C" fn xmlSAXParseEntity(
    mut sax: xmlSAXHandlerPtr,
    mut filename: *const std::ffi::c_char,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    ctxt = xmlCreateFileParserCtxt(filename);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = 0 as *mut std::ffi::c_void;
    }
    xmlParseExtParsedEnt(ctxt);
    if (*ctxt).wellFormed != 0 {
        ret = (*ctxt).myDoc;
    } else {
        ret = 0 as xmlDocPtr;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "13964:1"]
pub unsafe extern "C" fn xmlParseEntity(mut filename: *const std::ffi::c_char) -> xmlDocPtr {
    return xmlSAXParseEntity(0 as xmlSAXHandlerPtr, filename);
}
#[c2rust::src_loc = "13983:1"]
unsafe extern "C" fn xmlCreateEntityParserCtxtInternal(
    mut URL: *const xmlChar,
    mut ID: *const xmlChar,
    mut base: *const xmlChar,
    mut pctx: xmlParserCtxtPtr,
) -> xmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut directory: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut uri: *mut xmlChar = 0 as *mut xmlChar;
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        return 0 as xmlParserCtxtPtr;
    }
    if !pctx.is_null() {
        (*ctxt).options = (*pctx).options;
        (*ctxt)._private = (*pctx)._private;
        (*ctxt).input_id = (*pctx).input_id + 1 as std::ffi::c_int;
    }
    uri = xmlBuildURI(URL, base);
    if uri.is_null() {
        inputStream = xmlLoadExternalEntity(
            URL as *mut std::ffi::c_char,
            ID as *mut std::ffi::c_char,
            ctxt,
        );
        if inputStream.is_null() {
            xmlFreeParserCtxt(ctxt);
            return 0 as xmlParserCtxtPtr;
        }
        inputPush(ctxt, inputStream);
        if ((*ctxt).directory).is_null() && directory.is_null() {
            directory = xmlParserGetDirectory(URL as *mut std::ffi::c_char);
        }
        if ((*ctxt).directory).is_null() && !directory.is_null() {
            (*ctxt).directory = directory;
        }
    } else {
        inputStream = xmlLoadExternalEntity(
            uri as *mut std::ffi::c_char,
            ID as *mut std::ffi::c_char,
            ctxt,
        );
        if inputStream.is_null() {
            xmlFree.expect("non-null function pointer")(uri as *mut std::ffi::c_void);
            xmlFreeParserCtxt(ctxt);
            return 0 as xmlParserCtxtPtr;
        }
        inputPush(ctxt, inputStream);
        if ((*ctxt).directory).is_null() && directory.is_null() {
            directory = xmlParserGetDirectory(uri as *mut std::ffi::c_char);
        }
        if ((*ctxt).directory).is_null() && !directory.is_null() {
            (*ctxt).directory = directory;
        }
        xmlFree.expect("non-null function pointer")(uri as *mut std::ffi::c_void);
    }
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "14052:1"]
pub unsafe extern "C" fn xmlCreateEntityParserCtxt(
    mut URL: *const xmlChar,
    mut ID: *const xmlChar,
    mut base: *const xmlChar,
) -> xmlParserCtxtPtr {
    return xmlCreateEntityParserCtxtInternal(URL, ID, base, 0 as xmlParserCtxtPtr);
}
#[no_mangle]
#[c2rust::src_loc = "14076:1"]
pub unsafe extern "C" fn xmlCreateURLParserCtxt(
    mut filename: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut directory: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"cannot allocate parser context\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlParserCtxtPtr;
    }
    if options != 0 {
        xmlCtxtUseOptionsInternal(ctxt, options, 0 as *const std::ffi::c_char);
    }
    (*ctxt).linenumbers = 1 as std::ffi::c_int;
    inputStream = xmlLoadExternalEntity(filename, 0 as *const std::ffi::c_char, ctxt);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlParserCtxtPtr;
    }
    inputPush(ctxt, inputStream);
    if ((*ctxt).directory).is_null() && directory.is_null() {
        directory = xmlParserGetDirectory(filename);
    }
    if ((*ctxt).directory).is_null() && !directory.is_null() {
        (*ctxt).directory = directory;
    }
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "14118:1"]
pub unsafe extern "C" fn xmlCreateFileParserCtxt(
    mut filename: *const std::ffi::c_char,
) -> xmlParserCtxtPtr {
    return xmlCreateURLParserCtxt(filename, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14144:1"]
pub unsafe extern "C" fn xmlSAXParseFileWithData(
    mut sax: xmlSAXHandlerPtr,
    mut filename: *const std::ffi::c_char,
    mut recovery: std::ffi::c_int,
    mut data: *mut std::ffi::c_void,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateFileParserCtxt(filename);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
    }
    xmlDetectSAX2(ctxt);
    if !data.is_null() {
        (*ctxt)._private = data;
    }
    if ((*ctxt).directory).is_null() {
        (*ctxt).directory = xmlParserGetDirectory(filename);
    }
    (*ctxt).recovery = recovery;
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 || recovery != 0 {
        ret = (*ctxt).myDoc;
        if !ret.is_null() {
            if (*(*(*ctxt).input).buf).compressed > 0 as std::ffi::c_int {
                (*ret).compression = 9 as std::ffi::c_int;
            } else {
                (*ret).compression = (*(*(*ctxt).input).buf).compressed;
            }
        }
    } else {
        ret = 0 as xmlDocPtr;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "14209:1"]
pub unsafe extern "C" fn xmlSAXParseFile(
    mut sax: xmlSAXHandlerPtr,
    mut filename: *const std::ffi::c_char,
    mut recovery: std::ffi::c_int,
) -> xmlDocPtr {
    return xmlSAXParseFileWithData(sax, filename, recovery, 0 as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "14226:1"]
pub unsafe extern "C" fn xmlRecoverDoc(mut cur: *const xmlChar) -> xmlDocPtr {
    return xmlSAXParseDoc(0 as xmlSAXHandlerPtr, cur, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14242:1"]
pub unsafe extern "C" fn xmlParseFile(mut filename: *const std::ffi::c_char) -> xmlDocPtr {
    return xmlSAXParseFile(0 as xmlSAXHandlerPtr, filename, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14259:1"]
pub unsafe extern "C" fn xmlRecoverFile(mut filename: *const std::ffi::c_char) -> xmlDocPtr {
    return xmlSAXParseFile(0 as xmlSAXHandlerPtr, filename, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14275:1"]
pub unsafe extern "C" fn xmlSetupParserForBuffer(
    mut ctxt: xmlParserCtxtPtr,
    mut buffer: *const xmlChar,
    mut filename: *const std::ffi::c_char,
) {
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ctxt.is_null() || buffer.is_null() {
        return;
    }
    input = xmlNewInputStream(ctxt);
    if input.is_null() {
        xmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"parsing new buffer: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlClearParserCtxt(ctxt);
        return;
    }
    xmlClearParserCtxt(ctxt);
    if !filename.is_null() {
        (*input).filename = xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
    }
    (*input).base = buffer;
    (*input).cur = buffer;
    (*input).end = &*buffer
        .offset(
            (xmlStrlen as unsafe extern "C" fn(*const xmlChar) -> std::ffi::c_int)(buffer) as isize,
        ) as *const xmlChar;
    inputPush(ctxt, input);
}
#[no_mangle]
#[c2rust::src_loc = "14311:1"]
pub unsafe extern "C" fn xmlSAXUserParseFile(
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut filename: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    ctxt = xmlCreateFileParserCtxt(filename);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).sax != __xmlDefaultSAXHandler() as xmlSAXHandlerPtr {
        xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
    }
    (*ctxt).sax = sax as *mut _xmlSAXHandler;
    xmlDetectSAX2(ctxt);
    if !user_data.is_null() {
        (*ctxt).userData = user_data;
    }
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 {
        ret = 0 as std::ffi::c_int;
    } else if (*ctxt).errNo != 0 as std::ffi::c_int {
        ret = (*ctxt).errNo;
    } else {
        ret = -(1 as std::ffi::c_int);
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    if !((*ctxt).myDoc).is_null() {
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "14364:1"]
pub unsafe extern "C" fn xmlCreateMemoryParserCtxt(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> xmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if buffer.is_null() {
        return 0 as xmlParserCtxtPtr;
    }
    if size <= 0 as std::ffi::c_int {
        return 0 as xmlParserCtxtPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        return 0 as xmlParserCtxtPtr;
    }
    buf = xmlParserInputBufferCreateMem(buffer, size, XML_CHAR_ENCODING_NONE);
    if buf.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlParserCtxtPtr;
    }
    input = xmlNewInputStream(ctxt);
    if input.is_null() {
        xmlFreeParserInputBuffer(buf);
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlParserCtxtPtr;
    }
    (*input).filename = 0 as *const std::ffi::c_char;
    (*input).buf = buf;
    xmlBufResetInput((*(*input).buf).buffer, input);
    inputPush(ctxt, input);
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "14421:1"]
pub unsafe extern "C" fn xmlSAXParseMemoryWithData(
    mut sax: xmlSAXHandlerPtr,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut recovery: std::ffi::c_int,
    mut data: *mut std::ffi::c_void,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateMemoryParserCtxt(buffer, size);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
    }
    xmlDetectSAX2(ctxt);
    if !data.is_null() {
        (*ctxt)._private = data;
    }
    (*ctxt).recovery = recovery;
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 || recovery != 0 {
        ret = (*ctxt).myDoc;
    } else {
        ret = 0 as xmlDocPtr;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "14472:1"]
pub unsafe extern "C" fn xmlSAXParseMemory(
    mut sax: xmlSAXHandlerPtr,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut recovery: std::ffi::c_int,
) -> xmlDocPtr {
    return xmlSAXParseMemoryWithData(sax, buffer, size, recovery, 0 as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "14488:1"]
pub unsafe extern "C" fn xmlParseMemory(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> xmlDocPtr {
    return xmlSAXParseMemory(0 as xmlSAXHandlerPtr, buffer, size, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14504:1"]
pub unsafe extern "C" fn xmlRecoverMemory(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> xmlDocPtr {
    return xmlSAXParseMemory(0 as xmlSAXHandlerPtr, buffer, size, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14520:1"]
pub unsafe extern "C" fn xmlSAXUserParseMemory(
    mut sax: xmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateMemoryParserCtxt(buffer, size);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).sax != __xmlDefaultSAXHandler() as xmlSAXHandlerPtr {
        xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
    }
    (*ctxt).sax = sax as *mut _xmlSAXHandler;
    xmlDetectSAX2(ctxt);
    if !user_data.is_null() {
        (*ctxt).userData = user_data;
    }
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 {
        ret = 0 as std::ffi::c_int;
    } else if (*ctxt).errNo != 0 as std::ffi::c_int {
        ret = (*ctxt).errNo;
    } else {
        ret = -(1 as std::ffi::c_int);
    }
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
    }
    if !((*ctxt).myDoc).is_null() {
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "14567:1"]
pub unsafe extern "C" fn xmlCreateDocParserCtxt(mut cur: *const xmlChar) -> xmlParserCtxtPtr {
    let mut len: std::ffi::c_int = 0;
    if cur.is_null() {
        return 0 as xmlParserCtxtPtr;
    }
    len = xmlStrlen(cur);
    return xmlCreateMemoryParserCtxt(cur as *const std::ffi::c_char, len);
}
#[no_mangle]
#[c2rust::src_loc = "14592:1"]
pub unsafe extern "C" fn xmlSAXParseDoc(
    mut sax: xmlSAXHandlerPtr,
    mut cur: *const xmlChar,
    mut recovery: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut oldsax: xmlSAXHandlerPtr = 0 as xmlSAXHandlerPtr;
    if cur.is_null() {
        return 0 as xmlDocPtr;
    }
    ctxt = xmlCreateDocParserCtxt(cur);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        oldsax = (*ctxt).sax as xmlSAXHandlerPtr;
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = 0 as *mut std::ffi::c_void;
    }
    xmlDetectSAX2(ctxt);
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 || recovery != 0 {
        ret = (*ctxt).myDoc;
    } else {
        ret = 0 as xmlDocPtr;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    if !sax.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "14633:1"]
pub unsafe extern "C" fn xmlParseDoc(mut cur: *const xmlChar) -> xmlDocPtr {
    return xmlSAXParseDoc(0 as xmlSAXHandlerPtr, cur, 0 as std::ffi::c_int);
}
#[c2rust::src_loc = "14647:31"]
static mut xmlEntityRefFunc: xmlEntityReferenceFunc = None;
#[c2rust::src_loc = "14657:1"]
unsafe extern "C" fn xmlAddEntityReference(
    mut ent: xmlEntityPtr,
    mut firstNode: xmlNodePtr,
    mut lastNode: xmlNodePtr,
) {
    if xmlEntityRefFunc.is_some() {
        (Some(xmlEntityRefFunc.expect("non-null function pointer")))
            .expect("non-null function pointer")(ent, firstNode, lastNode);
    }
}
#[no_mangle]
#[c2rust::src_loc = "14673:1"]
pub unsafe extern "C" fn xmlSetEntityReferenceFunc(mut func: xmlEntityReferenceFunc) {
    xmlEntityRefFunc = func;
}
#[c2rust::src_loc = "14691:12"]
static mut xmlParserInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "14701:1"]
pub unsafe extern "C" fn xmlInitParser() {
    if xmlParserInitialized != 0 as std::ffi::c_int {
        return;
    }
    __xmlGlobalInitMutexLock();
    if xmlParserInitialized == 0 as std::ffi::c_int {
        xmlInitThreads();
        xmlInitGlobals();
        if *__xmlGenericError()
            == Some(
                xmlGenericErrorDefaultFunc
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            )
            || (*__xmlGenericError()).is_none()
        {
            initGenericErrorDefaultFunc(0 as *mut xmlGenericErrorFunc);
        }
        xmlInitMemory();
        xmlInitializeDict();
        xmlInitCharEncodingHandlers();
        xmlDefaultSAXHandlerInit();
        xmlRegisterDefaultInputCallbacks();
        xmlRegisterDefaultOutputCallbacks();
        htmlInitAutoClose();
        htmlDefaultSAXHandlerInit();
        xmlXPathInit();
        xmlParserInitialized = 1 as std::ffi::c_int;
    }
    __xmlGlobalInitMutexUnlock();
}
#[no_mangle]
#[c2rust::src_loc = "14759:1"]
pub unsafe extern "C" fn xmlCleanupParser() {
    if xmlParserInitialized == 0 {
        return;
    }
    xmlCleanupCharEncodingHandlers();
    xmlCatalogCleanup();
    xmlDictCleanup();
    xmlCleanupInputCallbacks();
    xmlCleanupOutputCallbacks();
    xmlSchemaCleanupTypes();
    xmlRelaxNGCleanupTypes();
    xmlResetLastError();
    xmlCleanupGlobals();
    xmlCleanupThreads();
    xmlCleanupMemory();
    xmlParserInitialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "14808:1"]
pub unsafe extern "C" fn xmlCtxtReset(mut ctxt: xmlParserCtxtPtr) {
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if ctxt.is_null() {
        return;
    }
    dict = (*ctxt).dict;
    loop {
        input = inputPop(ctxt);
        if input.is_null() {
            break;
        }
        xmlFreeInputStream(input);
    }
    (*ctxt).inputNr = 0 as std::ffi::c_int;
    (*ctxt).input = 0 as xmlParserInputPtr;
    (*ctxt).spaceNr = 0 as std::ffi::c_int;
    if !((*ctxt).spaceTab).is_null() {
        *((*ctxt).spaceTab).offset(0 as std::ffi::c_int as isize) = -(1 as std::ffi::c_int);
        (*ctxt).space =
            &mut *((*ctxt).spaceTab).offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_int;
    } else {
        (*ctxt).space = 0 as *mut std::ffi::c_int;
    }
    (*ctxt).nodeNr = 0 as std::ffi::c_int;
    (*ctxt).node = 0 as xmlNodePtr;
    (*ctxt).nameNr = 0 as std::ffi::c_int;
    (*ctxt).name = 0 as *const xmlChar;
    if !((*ctxt).version).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*ctxt).version) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*ctxt).version as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    (*ctxt).version = 0 as *const xmlChar;
    if !((*ctxt).encoding).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*ctxt).encoding) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*ctxt).encoding as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    (*ctxt).encoding = 0 as *const xmlChar;
    if !((*ctxt).directory).is_null()
        && (dict.is_null()
            || xmlDictOwns(dict, (*ctxt).directory as *const xmlChar) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")((*ctxt).directory as *mut std::ffi::c_void);
    }
    (*ctxt).directory = 0 as *mut std::ffi::c_char;
    if !((*ctxt).extSubURI).is_null()
        && (dict.is_null()
            || xmlDictOwns(dict, (*ctxt).extSubURI as *const xmlChar) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*ctxt).extSubURI as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    (*ctxt).extSubURI = 0 as *mut xmlChar;
    if !((*ctxt).extSubSystem).is_null()
        && (dict.is_null()
            || xmlDictOwns(dict, (*ctxt).extSubSystem as *const xmlChar) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*ctxt).extSubSystem as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    (*ctxt).extSubSystem = 0 as *mut xmlChar;
    if !((*ctxt).myDoc).is_null() {
        xmlFreeDoc((*ctxt).myDoc);
    }
    (*ctxt).myDoc = 0 as xmlDocPtr;
    (*ctxt).standalone = -(1 as std::ffi::c_int);
    (*ctxt).hasExternalSubset = 0 as std::ffi::c_int;
    (*ctxt).hasPErefs = 0 as std::ffi::c_int;
    (*ctxt).html = 0 as std::ffi::c_int;
    (*ctxt).external = 0 as std::ffi::c_int;
    (*ctxt).instate = XML_PARSER_START;
    (*ctxt).token = 0 as std::ffi::c_int;
    (*ctxt).wellFormed = 1 as std::ffi::c_int;
    (*ctxt).nsWellFormed = 1 as std::ffi::c_int;
    (*ctxt).disableSAX = 0 as std::ffi::c_int;
    (*ctxt).valid = 1 as std::ffi::c_int;
    (*ctxt).record_info = 0 as std::ffi::c_int;
    (*ctxt).nbChars = 0 as std::ffi::c_long;
    (*ctxt).checkIndex = 0 as std::ffi::c_long;
    (*ctxt).inSubset = 0 as std::ffi::c_int;
    (*ctxt).errNo = XML_ERR_OK as std::ffi::c_int;
    (*ctxt).depth = 0 as std::ffi::c_int;
    (*ctxt).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
    (*ctxt).catalogs = 0 as *mut std::ffi::c_void;
    (*ctxt).nbentities = 0 as std::ffi::c_ulong;
    (*ctxt).sizeentities = 0 as std::ffi::c_ulong;
    (*ctxt).sizeentcopy = 0 as std::ffi::c_ulong;
    xmlInitNodeInfoSeq(&mut (*ctxt).node_seq);
    if !((*ctxt).attsDefault).is_null() {
        xmlHashFree(
            (*ctxt).attsDefault,
            Some(
                xmlHashDefaultDeallocator
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
        (*ctxt).attsDefault = 0 as xmlHashTablePtr;
    }
    if !((*ctxt).attsSpecial).is_null() {
        xmlHashFree((*ctxt).attsSpecial, None);
        (*ctxt).attsSpecial = 0 as xmlHashTablePtr;
    }
    if !((*ctxt).catalogs).is_null() {
        xmlCatalogFreeLocal((*ctxt).catalogs);
    }
    if (*ctxt).lastError.code != XML_ERR_OK as std::ffi::c_int {
        xmlResetError(&mut (*ctxt).lastError);
    }
}
#[no_mangle]
#[c2rust::src_loc = "14913:1"]
pub unsafe extern "C" fn xmlCtxtResetPush(
    mut ctxt: xmlParserCtxtPtr,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    if ctxt.is_null() {
        return 1 as std::ffi::c_int;
    }
    if encoding.is_null() && !chunk.is_null() && size >= 4 as std::ffi::c_int {
        enc = xmlDetectCharEncoding(chunk as *const std::ffi::c_uchar, size);
    }
    buf = xmlAllocParserInputBuffer(enc);
    if buf.is_null() {
        return 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(buf);
        return 1 as std::ffi::c_int;
    }
    xmlCtxtReset(ctxt);
    if ((*ctxt).pushTab).is_null() {
        (*ctxt).pushTab = xmlMalloc.expect("non-null function pointer")(
            (((*ctxt).nameMax * 3 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
        ) as *mut *mut std::ffi::c_void;
        if ((*ctxt).pushTab).is_null() {
            xmlErrMemory(ctxt, 0 as *const std::ffi::c_char);
            xmlFreeParserInputBuffer(buf);
            return 1 as std::ffi::c_int;
        }
    }
    if filename.is_null() {
        (*ctxt).directory = 0 as *mut std::ffi::c_char;
    } else {
        (*ctxt).directory = xmlParserGetDirectory(filename);
    }
    inputStream = xmlNewInputStream(ctxt);
    if inputStream.is_null() {
        xmlFreeParserInputBuffer(buf);
        return 1 as std::ffi::c_int;
    }
    if filename.is_null() {
        (*inputStream).filename = 0 as *const std::ffi::c_char;
    } else {
        (*inputStream).filename =
            xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
    }
    (*inputStream).buf = buf;
    xmlBufResetInput((*buf).buffer, inputStream);
    inputPush(ctxt, inputStream);
    if size > 0 as std::ffi::c_int
        && !chunk.is_null()
        && !((*ctxt).input).is_null()
        && !((*(*ctxt).input).buf).is_null()
    {
        let mut base: size_t = xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
        let mut cur: size_t =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        xmlParserInputBufferPush((*(*ctxt).input).buf, size, chunk);
        xmlBufSetInputBaseCur((*(*(*ctxt).input).buf).buffer, (*ctxt).input, base, cur);
    }
    if !encoding.is_null() {
        let mut hdlr: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        if !((*ctxt).encoding).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*ctxt).encoding = xmlStrdup(encoding as *const xmlChar);
        hdlr = xmlFindCharEncodingHandler(encoding);
        if !hdlr.is_null() {
            xmlSwitchToEncoding(ctxt, hdlr);
        } else {
            xmlFatalErrMsgStr(
                ctxt,
                XML_ERR_UNSUPPORTED_ENCODING,
                b"Unsupported encoding %s\n\0" as *const u8 as *const std::ffi::c_char,
                encoding as *mut xmlChar,
            );
        }
    } else if enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int {
        xmlSwitchEncoding(ctxt, enc);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "15016:1"]
unsafe extern "C" fn xmlCtxtUseOptionsInternal(
    mut ctxt: xmlParserCtxtPtr,
    mut options: std::ffi::c_int,
    mut encoding: *const std::ffi::c_char,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !encoding.is_null() {
        if !((*ctxt).encoding).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*ctxt).encoding = xmlStrdup(encoding as *const xmlChar);
    }
    if options & XML_PARSE_RECOVER as std::ffi::c_int != 0 {
        (*ctxt).recovery = 1 as std::ffi::c_int;
        options -= XML_PARSE_RECOVER as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_RECOVER as std::ffi::c_int;
    } else {
        (*ctxt).recovery = 0 as std::ffi::c_int;
    }
    if options & XML_PARSE_DTDLOAD as std::ffi::c_int != 0 {
        (*ctxt).loadsubset = XML_DETECT_IDS;
        options -= XML_PARSE_DTDLOAD as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_DTDLOAD as std::ffi::c_int;
    } else {
        (*ctxt).loadsubset = 0 as std::ffi::c_int;
    }
    if options & XML_PARSE_DTDATTR as std::ffi::c_int != 0 {
        (*ctxt).loadsubset |= XML_COMPLETE_ATTRS;
        options -= XML_PARSE_DTDATTR as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_DTDATTR as std::ffi::c_int;
    }
    if options & XML_PARSE_NOENT as std::ffi::c_int != 0 {
        (*ctxt).replaceEntities = 1 as std::ffi::c_int;
        options -= XML_PARSE_NOENT as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NOENT as std::ffi::c_int;
    } else {
        (*ctxt).replaceEntities = 0 as std::ffi::c_int;
    }
    if options & XML_PARSE_PEDANTIC as std::ffi::c_int != 0 {
        (*ctxt).pedantic = 1 as std::ffi::c_int;
        options -= XML_PARSE_PEDANTIC as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_PEDANTIC as std::ffi::c_int;
    } else {
        (*ctxt).pedantic = 0 as std::ffi::c_int;
    }
    if options & XML_PARSE_NOBLANKS as std::ffi::c_int != 0 {
        (*ctxt).keepBlanks = 0 as std::ffi::c_int;
        (*(*ctxt).sax).ignorableWhitespace = Some(
            xmlSAX2IgnorableWhitespace
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    std::ffi::c_int,
                ) -> (),
        ) as ignorableWhitespaceSAXFunc;
        options -= XML_PARSE_NOBLANKS as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NOBLANKS as std::ffi::c_int;
    } else {
        (*ctxt).keepBlanks = 1 as std::ffi::c_int;
    }
    if options & XML_PARSE_DTDVALID as std::ffi::c_int != 0 {
        (*ctxt).validate = 1 as std::ffi::c_int;
        if options & XML_PARSE_NOWARNING as std::ffi::c_int != 0 {
            (*ctxt).vctxt.warning = None;
        }
        if options & XML_PARSE_NOERROR as std::ffi::c_int != 0 {
            (*ctxt).vctxt.error = None;
        }
        options -= XML_PARSE_DTDVALID as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_DTDVALID as std::ffi::c_int;
    } else {
        (*ctxt).validate = 0 as std::ffi::c_int;
    }
    if options & XML_PARSE_NOWARNING as std::ffi::c_int != 0 {
        (*(*ctxt).sax).warning = None;
        options -= XML_PARSE_NOWARNING as std::ffi::c_int;
    }
    if options & XML_PARSE_NOERROR as std::ffi::c_int != 0 {
        (*(*ctxt).sax).error = None;
        (*(*ctxt).sax).fatalError = None;
        options -= XML_PARSE_NOERROR as std::ffi::c_int;
    }
    if options & XML_PARSE_SAX1 as std::ffi::c_int != 0 {
        (*(*ctxt).sax).startElement = Some(
            xmlSAX2StartElement
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *mut *const xmlChar,
                ) -> (),
        ) as startElementSAXFunc;
        (*(*ctxt).sax).endElement = Some(
            xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ) as endElementSAXFunc;
        (*(*ctxt).sax).startElementNs = None;
        (*(*ctxt).sax).endElementNs = None;
        (*(*ctxt).sax).initialized = 1 as std::ffi::c_uint;
        options -= XML_PARSE_SAX1 as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_SAX1 as std::ffi::c_int;
    }
    if options & XML_PARSE_NODICT as std::ffi::c_int != 0 {
        (*ctxt).dictNames = 0 as std::ffi::c_int;
        options -= XML_PARSE_NODICT as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NODICT as std::ffi::c_int;
    } else {
        (*ctxt).dictNames = 1 as std::ffi::c_int;
    }
    if options & XML_PARSE_NOCDATA as std::ffi::c_int != 0 {
        (*(*ctxt).sax).cdataBlock = None;
        options -= XML_PARSE_NOCDATA as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NOCDATA as std::ffi::c_int;
    }
    if options & XML_PARSE_NSCLEAN as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_NSCLEAN as std::ffi::c_int;
        options -= XML_PARSE_NSCLEAN as std::ffi::c_int;
    }
    if options & XML_PARSE_NONET as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_NONET as std::ffi::c_int;
        options -= XML_PARSE_NONET as std::ffi::c_int;
    }
    if options & XML_PARSE_COMPACT as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_COMPACT as std::ffi::c_int;
        options -= XML_PARSE_COMPACT as std::ffi::c_int;
    }
    if options & XML_PARSE_OLD10 as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_OLD10 as std::ffi::c_int;
        options -= XML_PARSE_OLD10 as std::ffi::c_int;
    }
    if options & XML_PARSE_NOBASEFIX as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_NOBASEFIX as std::ffi::c_int;
        options -= XML_PARSE_NOBASEFIX as std::ffi::c_int;
    }
    if options & XML_PARSE_HUGE as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_HUGE as std::ffi::c_int;
        options -= XML_PARSE_HUGE as std::ffi::c_int;
        if !((*ctxt).dict).is_null() {
            xmlDictSetLimit((*ctxt).dict, 0 as size_t);
        }
    }
    if options & XML_PARSE_OLDSAX as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_OLDSAX as std::ffi::c_int;
        options -= XML_PARSE_OLDSAX as std::ffi::c_int;
    }
    if options & XML_PARSE_IGNORE_ENC as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_IGNORE_ENC as std::ffi::c_int;
        options -= XML_PARSE_IGNORE_ENC as std::ffi::c_int;
    }
    if options & XML_PARSE_BIG_LINES as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_BIG_LINES as std::ffi::c_int;
        options -= XML_PARSE_BIG_LINES as std::ffi::c_int;
    }
    (*ctxt).linenumbers = 1 as std::ffi::c_int;
    return options;
}
#[no_mangle]
#[c2rust::src_loc = "15157:1"]
pub unsafe extern "C" fn xmlCtxtUseOptions(
    mut ctxt: xmlParserCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlCtxtUseOptionsInternal(ctxt, options, 0 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "15175:1"]
unsafe extern "C" fn xmlDoRead(
    mut ctxt: xmlParserCtxtPtr,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
    mut reuse: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    xmlCtxtUseOptionsInternal(ctxt, options, encoding);
    if !encoding.is_null() {
        let mut hdlr: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        hdlr = xmlFindCharEncodingHandler(encoding);
        if !hdlr.is_null() {
            xmlSwitchToEncoding(ctxt, hdlr);
        }
    }
    if !URL.is_null() && !((*ctxt).input).is_null() && ((*(*ctxt).input).filename).is_null() {
        (*(*ctxt).input).filename = xmlStrdup(URL as *const xmlChar) as *mut std::ffi::c_char;
    }
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 || (*ctxt).recovery != 0 {
        ret = (*ctxt).myDoc;
    } else {
        ret = 0 as xmlDocPtr;
        if !((*ctxt).myDoc).is_null() {
            xmlFreeDoc((*ctxt).myDoc);
        }
    }
    (*ctxt).myDoc = 0 as xmlDocPtr;
    if reuse == 0 {
        xmlFreeParserCtxt(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "15220:1"]
pub unsafe extern "C" fn xmlReadDoc(
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    if cur.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    ctxt = xmlCreateDocParserCtxt(cur);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    return xmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15245:1"]
pub unsafe extern "C" fn xmlReadFile(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateURLParserCtxt(filename, options);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    return xmlDoRead(
        ctxt,
        0 as *const std::ffi::c_char,
        encoding,
        options,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "15269:1"]
pub unsafe extern "C" fn xmlReadMemory(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateMemoryParserCtxt(buffer, size);
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    return xmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15294:1"]
pub unsafe extern "C" fn xmlReadFd(
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if fd < 0 as std::ffi::c_int {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as xmlDocPtr;
    }
    (*input).closecallback = None;
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15337:1"]
pub unsafe extern "C" fn xmlReadIO(
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ioread.is_none() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as xmlDocPtr;
    }
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15384:1"]
pub unsafe extern "C" fn xmlCtxtReadDoc(
    mut ctxt: xmlParserCtxtPtr,
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if cur.is_null() {
        return 0 as xmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    xmlCtxtReset(ctxt);
    stream = xmlNewStringInputStream(ctxt, cur);
    if stream.is_null() {
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15418:1"]
pub unsafe extern "C" fn xmlCtxtReadFile(
    mut ctxt: xmlParserCtxtPtr,
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if filename.is_null() {
        return 0 as xmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    xmlCtxtReset(ctxt);
    stream = xmlLoadExternalEntity(filename, 0 as *const std::ffi::c_char, ctxt);
    if stream.is_null() {
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(
        ctxt,
        0 as *const std::ffi::c_char,
        encoding,
        options,
        1 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "15454:1"]
pub unsafe extern "C" fn xmlCtxtReadMemory(
    mut ctxt: xmlParserCtxtPtr,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    if buffer.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    xmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateMem(buffer, size, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as xmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15499:1"]
pub unsafe extern "C" fn xmlCtxtReadFd(
    mut ctxt: xmlParserCtxtPtr,
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if fd < 0 as std::ffi::c_int {
        return 0 as xmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    xmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as xmlDocPtr;
    }
    (*input).closecallback = None;
    stream = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "15543:1"]
pub unsafe extern "C" fn xmlCtxtReadIO(
    mut ctxt: xmlParserCtxtPtr,
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ioread.is_none() {
        return 0 as xmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as xmlDocPtr;
    }
    xmlInitParser();
    xmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as xmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlDocPtr;
    }
    inputPush(ctxt, stream);
    return xmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
