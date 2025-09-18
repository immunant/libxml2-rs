use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:15"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "48:11"]
        pub fn xmlCharStrdup(cur: *const std::ffi::c_char) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:15"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:22"]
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "141:8"]
    pub struct _xmlOutputBuffer {
        pub context: *mut std::ffi::c_void,
        pub writecallback: xmlOutputWriteCallback,
        pub closecallback: xmlOutputCloseCallback,
        pub encoder: xmlCharEncodingHandlerPtr,
        pub buffer: xmlBufPtr,
        pub conv: xmlBufPtr,
        pub written: std::ffi::c_int,
        pub error: std::ffi::c_int,
    }
    #[c2rust::src_loc = "110:1"]
    pub type xmlOutputCloseCallback =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "100:1"]
    pub type xmlOutputWriteCallback = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const std::ffi::c_char,
            std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    use super::encoding_h::{
        xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr, XML_CHAR_ENCODING_NONE,
    };
    use super::tree_h::{xmlBufPtr, xmlOutputBufferPtr, xmlParserInputBufferPtr};
    extern "C" {
        #[c2rust::src_loc = "210:1"]
        pub fn __xmlParserInputBufferCreateFilename(
            URI: *const std::ffi::c_char,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "277:1"]
        pub fn __xmlOutputBufferCreateFilename(
            URI: *const std::ffi::c_char,
            encoder: xmlCharEncodingHandlerPtr,
            compression: std::ffi::c_int,
        ) -> xmlOutputBufferPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:22"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    #[c2rust::src_loc = "31:1"]
    pub type xmlOutputBuffer = _xmlOutputBuffer;
    #[c2rust::src_loc = "32:1"]
    pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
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
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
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
    #[c2rust::src_loc = "56:9"]
    pub const BASE_BUFFER_SIZE: std::ffi::c_int = unsafe { 4096 as std::ffi::c_int };
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::{_xmlOutputBuffer, _xmlParserInputBuffer};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:22"]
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
}
#[c2rust::header_src = "/usr/include/iconv.h:22"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:22"]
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
    use super::tree_h::{
        xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr, xmlParserInputBufferPtr,
        xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:22"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:22"]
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
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "875:11"]
        pub fn xmlParserError(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
        #[c2rust::src_loc = "879:11"]
        pub fn xmlParserWarning(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:22"]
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
    use super::tree_h::{_xmlDoc, _xmlDtd, _xmlNode, xmlElementType};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:22"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:22"]
pub mod threads_h {
    #[c2rust::src_loc = "24:1"]
    pub type xmlMutexPtr = *mut xmlMutex;
    #[c2rust::src_loc = "23:1"]
    pub type xmlMutex = _xmlMutex;
    use super::globals_h::xmlGlobalStatePtr;
    extern "C" {
        #[c2rust::src_loc = "23:16"]
        pub type _xmlMutex;
        #[c2rust::src_loc = "39:11"]
        pub fn xmlNewMutex() -> xmlMutexPtr;
        #[c2rust::src_loc = "41:11"]
        pub fn xmlMutexLock(tok: xmlMutexPtr);
        #[c2rust::src_loc = "43:11"]
        pub fn xmlMutexUnlock(tok: xmlMutexPtr);
        #[c2rust::src_loc = "45:11"]
        pub fn xmlFreeMutex(tok: xmlMutexPtr);
        #[c2rust::src_loc = "68:11"]
        pub fn xmlIsMainThread() -> std::ffi::c_int;
        #[c2rust::src_loc = "72:11"]
        pub fn xmlGetGlobalState() -> xmlGlobalStatePtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:22"]
pub mod globals_h {
    #[c2rust::src_loc = "41:1"]
    pub type xmlParserInputBufferCreateFilenameFunc = Option<
        unsafe extern "C" fn(*const std::ffi::c_char, xmlCharEncoding) -> xmlParserInputBufferPtr,
    >;
    #[c2rust::src_loc = "56:1"]
    pub type xmlOutputBufferCreateFilenameFunc = Option<
        unsafe extern "C" fn(
            *const std::ffi::c_char,
            xmlCharEncodingHandlerPtr,
            std::ffi::c_int,
        ) -> xmlOutputBufferPtr,
    >;
    #[c2rust::src_loc = "110:1"]
    pub type xmlRegisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    #[c2rust::src_loc = "117:1"]
    pub type xmlDeregisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "121:8"]
    pub struct _xmlGlobalState {
        pub xmlParserVersion: *const std::ffi::c_char,
        pub xmlDefaultSAXLocator: xmlSAXLocator,
        pub xmlDefaultSAXHandler: xmlSAXHandlerV1,
        pub docbDefaultSAXHandler: xmlSAXHandlerV1,
        pub htmlDefaultSAXHandler: xmlSAXHandlerV1,
        pub xmlFree: xmlFreeFunc,
        pub xmlMalloc: xmlMallocFunc,
        pub xmlMemStrdup: xmlStrdupFunc,
        pub xmlRealloc: xmlReallocFunc,
        pub xmlGenericError: xmlGenericErrorFunc,
        pub xmlStructuredError: xmlStructuredErrorFunc,
        pub xmlGenericErrorContext: *mut std::ffi::c_void,
        pub oldXMLWDcompatibility: std::ffi::c_int,
        pub xmlBufferAllocScheme: xmlBufferAllocationScheme,
        pub xmlDefaultBufferSize: std::ffi::c_int,
        pub xmlSubstituteEntitiesDefaultValue: std::ffi::c_int,
        pub xmlDoValidityCheckingDefaultValue: std::ffi::c_int,
        pub xmlGetWarningsDefaultValue: std::ffi::c_int,
        pub xmlKeepBlanksDefaultValue: std::ffi::c_int,
        pub xmlLineNumbersDefaultValue: std::ffi::c_int,
        pub xmlLoadExtDtdDefaultValue: std::ffi::c_int,
        pub xmlParserDebugEntities: std::ffi::c_int,
        pub xmlPedanticParserDefaultValue: std::ffi::c_int,
        pub xmlSaveNoEmptyTags: std::ffi::c_int,
        pub xmlIndentTreeOutput: std::ffi::c_int,
        pub xmlTreeIndentString: *const std::ffi::c_char,
        pub xmlRegisterNodeDefaultValue: xmlRegisterNodeFunc,
        pub xmlDeregisterNodeDefaultValue: xmlDeregisterNodeFunc,
        pub xmlMallocAtomic: xmlMallocFunc,
        pub xmlLastError: xmlError,
        pub xmlParserInputBufferCreateFilenameValue: xmlParserInputBufferCreateFilenameFunc,
        pub xmlOutputBufferCreateFilenameValue: xmlOutputBufferCreateFilenameFunc,
        pub xmlStructuredErrorContext: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "119:1"]
    pub type xmlGlobalState = _xmlGlobalState;
    #[c2rust::src_loc = "120:1"]
    pub type xmlGlobalStatePtr = *mut xmlGlobalState;
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandlerPtr};
    use super::parser_h::xmlSAXHandlerV1;
    use super::tree_h::{
        xmlBufferAllocationScheme, xmlNodePtr, xmlOutputBufferPtr, xmlParserInputBufferPtr,
        xmlSAXLocator,
    };
    use super::xmlerror_h::{xmlError, xmlGenericErrorFunc, xmlStructuredErrorFunc};
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlversion.h:15"]
pub mod xmlversion_h {
    #[c2rust::src_loc = "46:9"]
    pub const LIBXML_VERSION_STRING: [std::ffi::c_char; 6] =
        unsafe { *::core::mem::transmute::<&[u8; 6], &[std::ffi::c_char; 6]>(b"20909\0") };
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:15"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "87:12"]
        pub static mut __xmlRegisterCallbacks: std::ffi::c_int;
        #[c2rust::src_loc = "106:1"]
        pub fn __xmlGlobalInitMutexDestroy();
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:18"]
pub mod stdlib_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "672:1"]
        pub fn malloc(__size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "683:1"]
        pub fn realloc(__ptr: *mut std::ffi::c_void, __size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/usr/include/string.h:20"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:22"]
pub mod SAX2_h {
    use super::tree_h::{
        xmlElementContent, xmlElementContentPtr, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr,
        xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:11"]
        pub fn xmlSAX2GetPublicId(ctx: *mut std::ffi::c_void) -> *const xmlChar;
        #[c2rust::src_loc = "26:11"]
        pub fn xmlSAX2GetSystemId(ctx: *mut std::ffi::c_void) -> *const xmlChar;
        #[c2rust::src_loc = "28:11"]
        pub fn xmlSAX2SetDocumentLocator(ctx: *mut std::ffi::c_void, loc: xmlSAXLocatorPtr);
        #[c2rust::src_loc = "32:11"]
        pub fn xmlSAX2GetLineNumber(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "34:11"]
        pub fn xmlSAX2GetColumnNumber(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "37:11"]
        pub fn xmlSAX2IsStandalone(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "39:11"]
        pub fn xmlSAX2HasInternalSubset(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "41:11"]
        pub fn xmlSAX2HasExternalSubset(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "44:11"]
        pub fn xmlSAX2InternalSubset(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        );
        #[c2rust::src_loc = "49:11"]
        pub fn xmlSAX2ExternalSubset(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        );
        #[c2rust::src_loc = "54:11"]
        pub fn xmlSAX2GetEntity(ctx: *mut std::ffi::c_void, name: *const xmlChar) -> xmlEntityPtr;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlSAX2GetParameterEntity(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
        ) -> xmlEntityPtr;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlSAX2ResolveEntity(
            ctx: *mut std::ffi::c_void,
            publicId: *const xmlChar,
            systemId: *const xmlChar,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlSAX2EntityDecl(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            publicId: *const xmlChar,
            systemId: *const xmlChar,
            content: *mut xmlChar,
        );
        #[c2rust::src_loc = "72:11"]
        pub fn xmlSAX2AttributeDecl(
            ctx: *mut std::ffi::c_void,
            elem: *const xmlChar,
            fullname: *const xmlChar,
            type_0: std::ffi::c_int,
            def: std::ffi::c_int,
            defaultValue: *const xmlChar,
            tree: xmlEnumerationPtr,
        );
        #[c2rust::src_loc = "80:11"]
        pub fn xmlSAX2ElementDecl(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            content: xmlElementContentPtr,
        );
        #[c2rust::src_loc = "85:11"]
        pub fn xmlSAX2NotationDecl(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            publicId: *const xmlChar,
            systemId: *const xmlChar,
        );
        #[c2rust::src_loc = "90:11"]
        pub fn xmlSAX2UnparsedEntityDecl(
            ctx: *mut std::ffi::c_void,
            name: *const xmlChar,
            publicId: *const xmlChar,
            systemId: *const xmlChar,
            notationName: *const xmlChar,
        );
        #[c2rust::src_loc = "97:11"]
        pub fn xmlSAX2StartDocument(ctx: *mut std::ffi::c_void);
        #[c2rust::src_loc = "99:11"]
        pub fn xmlSAX2EndDocument(ctx: *mut std::ffi::c_void);
        #[c2rust::src_loc = "104:11"]
        pub fn xmlSAX2StartElement(
            ctx: *mut std::ffi::c_void,
            fullname: *const xmlChar,
            atts: *mut *const xmlChar,
        );
        #[c2rust::src_loc = "108:11"]
        pub fn xmlSAX2EndElement(ctx: *mut std::ffi::c_void, name: *const xmlChar);
        #[c2rust::src_loc = "127:11"]
        pub fn xmlSAX2Reference(ctx: *mut std::ffi::c_void, name: *const xmlChar);
        #[c2rust::src_loc = "130:11"]
        pub fn xmlSAX2Characters(
            ctx: *mut std::ffi::c_void,
            ch: *const xmlChar,
            len: std::ffi::c_int,
        );
        #[c2rust::src_loc = "134:11"]
        pub fn xmlSAX2IgnorableWhitespace(
            ctx: *mut std::ffi::c_void,
            ch: *const xmlChar,
            len: std::ffi::c_int,
        );
        #[c2rust::src_loc = "138:11"]
        pub fn xmlSAX2ProcessingInstruction(
            ctx: *mut std::ffi::c_void,
            target: *const xmlChar,
            data: *const xmlChar,
        );
        #[c2rust::src_loc = "142:11"]
        pub fn xmlSAX2Comment(ctx: *mut std::ffi::c_void, value: *const xmlChar);
        #[c2rust::src_loc = "145:11"]
        pub fn xmlSAX2CDataBlock(
            ctx: *mut std::ffi::c_void,
            value: *const xmlChar,
            len: std::ffi::c_int,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX.h:151"]
pub mod SAX_h {
    use super::parser_h::xmlSAXHandlerV1;
    extern "C" {
        #[c2rust::src_loc = "154:11"]
        pub fn initxmlDefaultSAXHandler(hdlr: *mut xmlSAXHandlerV1, warning: std::ffi::c_int);
        #[c2rust::src_loc = "158:11"]
        pub fn inithtmlDefaultSAXHandler(hdlr: *mut xmlSAXHandlerV1);
        #[c2rust::src_loc = "162:11"]
        pub fn initdocbDefaultSAXHandler(hdlr: *mut xmlSAXHandlerV1);
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:18"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_size_t_h::size_t;
use self::dict_h::_xmlDict;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, XML_CHAR_ENCODING_2022_JP,
    XML_CHAR_ENCODING_8859_1, XML_CHAR_ENCODING_8859_2, XML_CHAR_ENCODING_8859_3,
    XML_CHAR_ENCODING_8859_4, XML_CHAR_ENCODING_8859_5, XML_CHAR_ENCODING_8859_6,
    XML_CHAR_ENCODING_8859_7, XML_CHAR_ENCODING_8859_8, XML_CHAR_ENCODING_8859_9,
    XML_CHAR_ENCODING_ASCII, XML_CHAR_ENCODING_EBCDIC, XML_CHAR_ENCODING_ERROR,
    XML_CHAR_ENCODING_EUC_JP, XML_CHAR_ENCODING_NONE, XML_CHAR_ENCODING_SHIFT_JIS,
    XML_CHAR_ENCODING_UCS2, XML_CHAR_ENCODING_UCS4BE, XML_CHAR_ENCODING_UCS4LE,
    XML_CHAR_ENCODING_UCS4_2143, XML_CHAR_ENCODING_UCS4_3412, XML_CHAR_ENCODING_UTF16BE,
    XML_CHAR_ENCODING_UTF16LE, XML_CHAR_ENCODING_UTF8,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::globals_h::{
    _xmlGlobalState, xmlDeregisterNodeFunc, xmlGlobalState, xmlGlobalStatePtr,
    xmlOutputBufferCreateFilenameFunc, xmlParserInputBufferCreateFilenameFunc, xmlRegisterNodeFunc,
};
pub use self::iconv_h::iconv_t;
use self::libxml_h::{__xmlGlobalInitMutexDestroy, __xmlRegisterCallbacks};
pub use self::parser_h::{
    _xmlParserInput, _xmlSAXHandlerV1, _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc,
    charactersSAXFunc, commentSAXFunc, elementDeclSAXFunc, endDocumentSAXFunc, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlParserInputDeallocate, xmlSAXHandlerV1,
};
use self::stdlib_h::{free, malloc, realloc};
use self::string_h::memset;
pub use self::threads_h::{
    _xmlMutex, xmlFreeMutex, xmlGetGlobalState, xmlIsMainThread, xmlMutex, xmlMutexLock,
    xmlMutexPtr, xmlMutexUnlock, xmlNewMutex,
};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttributeType, xmlBuf, xmlBufPtr, xmlBufferAllocationScheme, xmlElementContent,
    xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsType,
    xmlOutputBuffer, xmlOutputBufferPtr, xmlParserInput, xmlParserInputBuffer,
    xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr, BASE_BUFFER_SIZE,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_BUFFER_ALLOC_BOUNDED, XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT,
    XML_BUFFER_ALLOC_HYBRID, XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT,
    XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE, XML_ELEMENT_CONTENT_OPT,
    XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA, XML_ELEMENT_CONTENT_PLUS,
    XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE,
    XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::xmlIO_h::{
    __xmlOutputBufferCreateFilename, __xmlParserInputBufferCreateFilename, _xmlOutputBuffer,
    _xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback, xmlOutputCloseCallback,
    xmlOutputWriteCallback,
};
pub use self::xmlerror_h::{
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlParserError,
    xmlParserWarning, xmlStructuredErrorFunc, XML_ERR_ERROR, XML_ERR_FATAL, XML_ERR_NONE,
    XML_ERR_WARNING,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
pub use self::xmlstring_h::{xmlChar, xmlCharStrdup, xmlStrdup};
pub use self::xmlversion_h::LIBXML_VERSION_STRING;
use self::SAX2_h::{
    xmlSAX2AttributeDecl, xmlSAX2CDataBlock, xmlSAX2Characters, xmlSAX2Comment, xmlSAX2ElementDecl,
    xmlSAX2EndDocument, xmlSAX2EndElement, xmlSAX2EntityDecl, xmlSAX2ExternalSubset,
    xmlSAX2GetColumnNumber, xmlSAX2GetEntity, xmlSAX2GetLineNumber, xmlSAX2GetParameterEntity,
    xmlSAX2GetPublicId, xmlSAX2GetSystemId, xmlSAX2HasExternalSubset, xmlSAX2HasInternalSubset,
    xmlSAX2IgnorableWhitespace, xmlSAX2InternalSubset, xmlSAX2IsStandalone, xmlSAX2NotationDecl,
    xmlSAX2ProcessingInstruction, xmlSAX2Reference, xmlSAX2ResolveEntity,
    xmlSAX2SetDocumentLocator, xmlSAX2StartDocument, xmlSAX2StartElement,
    xmlSAX2UnparsedEntityDecl,
};
use self::SAX_h::{initdocbDefaultSAXHandler, inithtmlDefaultSAXHandler, initxmlDefaultSAXHandler};
pub use self::__stddef_null_h::NULL;
extern "C" {
    #[c2rust::src_loc = "307:1"]
    pub fn xmlGenericErrorDefaultFunc(
        ctx: *mut std::ffi::c_void,
        msg: *const std::ffi::c_char,
        ...
    );
}
#[c2rust::src_loc = "40:20"]
static mut xmlThrDefMutex: xmlMutexPtr = NULL as xmlMutexPtr;
#[no_mangle]
#[c2rust::src_loc = "47:1"]
pub unsafe extern "C" fn xmlInitGlobals() {
    if xmlThrDefMutex.is_null() {
        xmlThrDefMutex = xmlNewMutex();
    }
}
#[no_mangle]
#[c2rust::src_loc = "58:1"]
pub unsafe extern "C" fn xmlCleanupGlobals() {
    if !xmlThrDefMutex.is_null() {
        xmlFreeMutex(xmlThrDefMutex);
        xmlThrDefMutex = NULL as xmlMutexPtr;
    }
    __xmlGlobalInitMutexDestroy();
}
#[no_mangle]
#[c2rust::src_loc = "95:13"]
pub static mut xmlFree: xmlFreeFunc =
    unsafe { Some(free as unsafe extern "C" fn(*mut std::ffi::c_void) -> ()) };
#[no_mangle]
#[c2rust::src_loc = "104:15"]
pub static mut xmlMalloc: xmlMallocFunc =
    unsafe { Some(malloc as unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void) };
#[no_mangle]
#[c2rust::src_loc = "115:15"]
pub static mut xmlMallocAtomic: xmlMallocFunc =
    unsafe { Some(malloc as unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void) };
#[no_mangle]
#[c2rust::src_loc = "125:16"]
pub static mut xmlRealloc: xmlReallocFunc = unsafe {
    Some(realloc as unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void)
};
#[c2rust::src_loc = "134:1"]
unsafe extern "C" fn xmlPosixStrdup(mut cur: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    return xmlCharStrdup(cur) as *mut std::ffi::c_char;
}
#[no_mangle]
#[c2rust::src_loc = "146:15"]
pub static mut xmlMemStrdup: xmlStrdupFunc = unsafe {
    Some(xmlPosixStrdup as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char)
};
#[no_mangle]
#[c2rust::src_loc = "187:13"]
pub static mut xmlParserVersion: *const std::ffi::c_char =
    b"20909\0" as *const u8 as *const std::ffi::c_char;
#[no_mangle]
#[c2rust::src_loc = "195:27"]
pub static mut xmlBufferAllocScheme: xmlBufferAllocationScheme = XML_BUFFER_ALLOC_EXACT;
#[c2rust::src_loc = "196:34"]
static mut xmlBufferAllocSchemeThrDef: xmlBufferAllocationScheme = XML_BUFFER_ALLOC_EXACT;
#[no_mangle]
#[c2rust::src_loc = "202:5"]
pub static mut xmlDefaultBufferSize: std::ffi::c_int = BASE_BUFFER_SIZE;
#[c2rust::src_loc = "203:12"]
static mut xmlDefaultBufferSizeThrDef: std::ffi::c_int = BASE_BUFFER_SIZE;
#[no_mangle]
#[c2rust::src_loc = "214:5"]
pub static mut oldXMLWDcompatibility: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "222:5"]
pub static mut xmlParserDebugEntities: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "223:12"]
static mut xmlParserDebugEntitiesThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "230:5"]
pub static mut xmlDoValidityCheckingDefaultValue: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "231:12"]
static mut xmlDoValidityCheckingDefaultValueThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "238:5"]
pub static mut xmlGetWarningsDefaultValue: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "239:12"]
static mut xmlGetWarningsDefaultValueThrDef: std::ffi::c_int = 1 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "247:5"]
pub static mut xmlLoadExtDtdDefaultValue: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "248:12"]
static mut xmlLoadExtDtdDefaultValueThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "255:5"]
pub static mut xmlPedanticParserDefaultValue: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "256:12"]
static mut xmlPedanticParserDefaultValueThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "265:5"]
pub static mut xmlLineNumbersDefaultValue: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "266:12"]
static mut xmlLineNumbersDefaultValueThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "276:5"]
pub static mut xmlKeepBlanksDefaultValue: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "277:12"]
static mut xmlKeepBlanksDefaultValueThrDef: std::ffi::c_int = 1 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "287:5"]
pub static mut xmlSubstituteEntitiesDefaultValue: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "288:12"]
static mut xmlSubstituteEntitiesDefaultValueThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "290:21"]
pub static mut xmlRegisterNodeDefaultValue: xmlRegisterNodeFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlRegisterNodeFunc>(NULL as libc::intptr_t)
};
#[c2rust::src_loc = "291:28"]
static mut xmlRegisterNodeDefaultValueThrDef: xmlRegisterNodeFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlRegisterNodeFunc>(NULL as libc::intptr_t)
};
#[no_mangle]
#[c2rust::src_loc = "292:23"]
pub static mut xmlDeregisterNodeDefaultValue: xmlDeregisterNodeFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlDeregisterNodeFunc>(NULL as libc::intptr_t)
};
#[c2rust::src_loc = "293:30"]
static mut xmlDeregisterNodeDefaultValueThrDef: xmlDeregisterNodeFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlDeregisterNodeFunc>(NULL as libc::intptr_t)
};
#[no_mangle]
#[c2rust::src_loc = "295:40"]
pub static mut xmlParserInputBufferCreateFilenameValue: xmlParserInputBufferCreateFilenameFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlParserInputBufferCreateFilenameFunc>(
        NULL as libc::intptr_t,
    )
};
#[c2rust::src_loc = "296:47"]
static mut xmlParserInputBufferCreateFilenameValueThrDef: xmlParserInputBufferCreateFilenameFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlParserInputBufferCreateFilenameFunc>(
        NULL as libc::intptr_t,
    )
};
#[no_mangle]
#[c2rust::src_loc = "298:35"]
pub static mut xmlOutputBufferCreateFilenameValue: xmlOutputBufferCreateFilenameFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlOutputBufferCreateFilenameFunc>(
        NULL as libc::intptr_t,
    )
};
#[c2rust::src_loc = "299:42"]
static mut xmlOutputBufferCreateFilenameValueThrDef: xmlOutputBufferCreateFilenameFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlOutputBufferCreateFilenameFunc>(
        NULL as libc::intptr_t,
    )
};
#[no_mangle]
#[c2rust::src_loc = "315:21"]
pub static mut xmlGenericError: xmlGenericErrorFunc = unsafe {
    Some(
        xmlGenericErrorDefaultFunc
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    )
};
#[c2rust::src_loc = "316:28"]
static mut xmlGenericErrorThrDef: xmlGenericErrorFunc = unsafe {
    Some(
        xmlGenericErrorDefaultFunc
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    )
};
#[no_mangle]
#[c2rust::src_loc = "322:24"]
pub static mut xmlStructuredError: xmlStructuredErrorFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t)
};
#[c2rust::src_loc = "323:31"]
static mut xmlStructuredErrorThrDef: xmlStructuredErrorFunc = unsafe {
    ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t)
};
#[no_mangle]
#[c2rust::src_loc = "329:7"]
pub static mut xmlGenericErrorContext: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
#[c2rust::src_loc = "330:14"]
static mut xmlGenericErrorContextThrDef: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
#[no_mangle]
#[c2rust::src_loc = "336:7"]
pub static mut xmlStructuredErrorContext: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
#[c2rust::src_loc = "337:14"]
static mut xmlStructuredErrorContextThrDef: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
#[no_mangle]
#[c2rust::src_loc = "338:10"]
pub static mut xmlLastError: xmlError = _xmlError {
    domain: 0,
    code: 0,
    message: 0 as *const std::ffi::c_char as *mut std::ffi::c_char,
    level: XML_ERR_NONE,
    file: 0 as *const std::ffi::c_char as *mut std::ffi::c_char,
    line: 0,
    str1: 0 as *const std::ffi::c_char as *mut std::ffi::c_char,
    str2: 0 as *const std::ffi::c_char as *mut std::ffi::c_char,
    str3: 0 as *const std::ffi::c_char as *mut std::ffi::c_char,
    int1: 0,
    int2: 0,
    ctxt: 0 as *const std::ffi::c_void as *mut std::ffi::c_void,
    node: 0 as *const std::ffi::c_void as *mut std::ffi::c_void,
};
#[no_mangle]
#[c2rust::src_loc = "349:5"]
pub static mut xmlIndentTreeOutput: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "350:12"]
static mut xmlIndentTreeOutputThrDef: std::ffi::c_int = 1 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "357:13"]
pub static mut xmlTreeIndentString: *const std::ffi::c_char =
    b"  \0" as *const u8 as *const std::ffi::c_char;
#[c2rust::src_loc = "358:20"]
static mut xmlTreeIndentStringThrDef: *const std::ffi::c_char =
    b"  \0" as *const u8 as *const std::ffi::c_char;
#[no_mangle]
#[c2rust::src_loc = "368:5"]
pub static mut xmlSaveNoEmptyTags: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "369:12"]
static mut xmlSaveNoEmptyTagsThrDef: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "377:17"]
pub static mut xmlDefaultSAXHandler: xmlSAXHandlerV1 = unsafe {
    {
        let mut init = _xmlSAXHandlerV1 {
            internalSubset: Some(
                xmlSAX2InternalSubset
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: Some(
                xmlSAX2IsStandalone
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasInternalSubset: Some(
                xmlSAX2HasInternalSubset
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasExternalSubset: Some(
                xmlSAX2HasExternalSubset
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            resolveEntity: Some(
                xmlSAX2ResolveEntity
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> xmlParserInputPtr,
            ),
            getEntity: Some(
                xmlSAX2GetEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: Some(
                xmlSAX2EntityDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        *const xmlChar,
                        *const xmlChar,
                        *mut xmlChar,
                    ) -> (),
            ),
            notationDecl: Some(
                xmlSAX2NotationDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            attributeDecl: Some(
                xmlSAX2AttributeDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        std::ffi::c_int,
                        std::ffi::c_int,
                        *const xmlChar,
                        xmlEnumerationPtr,
                    ) -> (),
            ),
            elementDecl: Some(
                xmlSAX2ElementDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        xmlElementContentPtr,
                    ) -> (),
            ),
            unparsedEntityDecl: Some(
                xmlSAX2UnparsedEntityDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            setDocumentLocator: Some(
                xmlSAX2SetDocumentLocator
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: Some(
                xmlSAX2StartElement
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *mut *const xmlChar,
                    ) -> (),
            ),
            endElement: Some(
                xmlSAX2EndElement
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            reference: Some(
                xmlSAX2Reference
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            characters: Some(
                xmlSAX2Characters
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                xmlSAX2Characters
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: Some(
                xmlSAX2ProcessingInstruction
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            comment: Some(
                xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                xmlParserWarning
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                xmlSAX2GetParameterEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: Some(
                xmlSAX2CDataBlock
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            externalSubset: Some(
                xmlSAX2ExternalSubset
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            initialized: 0 as std::ffi::c_uint,
        };
        init
    }
};
#[no_mangle]
#[c2rust::src_loc = "415:15"]
pub static mut xmlDefaultSAXLocator: xmlSAXLocator = unsafe {
    {
        let mut init = _xmlSAXLocator {
            getPublicId: Some(
                xmlSAX2GetPublicId as unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar,
            ),
            getSystemId: Some(
                xmlSAX2GetSystemId as unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar,
            ),
            getLineNumber: Some(
                xmlSAX2GetLineNumber
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            getColumnNumber: Some(
                xmlSAX2GetColumnNumber
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
        };
        init
    }
};
#[no_mangle]
#[c2rust::src_loc = "428:17"]
pub static mut htmlDefaultSAXHandler: xmlSAXHandlerV1 = unsafe {
    {
        let mut init = _xmlSAXHandlerV1 {
            internalSubset: Some(
                xmlSAX2InternalSubset
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: ::core::mem::transmute::<libc::intptr_t, isStandaloneSAXFunc>(
                NULL as libc::intptr_t,
            ),
            hasInternalSubset: ::core::mem::transmute::<libc::intptr_t, hasInternalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            hasExternalSubset: ::core::mem::transmute::<libc::intptr_t, hasExternalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            resolveEntity: ::core::mem::transmute::<libc::intptr_t, resolveEntitySAXFunc>(
                NULL as libc::intptr_t,
            ),
            getEntity: Some(
                xmlSAX2GetEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: ::core::mem::transmute::<libc::intptr_t, entityDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            notationDecl: ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            attributeDecl: ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            elementDecl: ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            unparsedEntityDecl: ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            setDocumentLocator: Some(
                xmlSAX2SetDocumentLocator
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: Some(
                xmlSAX2StartElement
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *mut *const xmlChar,
                    ) -> (),
            ),
            endElement: Some(
                xmlSAX2EndElement
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            reference: ::core::mem::transmute::<libc::intptr_t, referenceSAXFunc>(
                NULL as libc::intptr_t,
            ),
            characters: Some(
                xmlSAX2Characters
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                xmlSAX2IgnorableWhitespace
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: Some(
                xmlSAX2ProcessingInstruction
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            comment: Some(
                xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                xmlParserWarning
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                xmlSAX2GetParameterEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: Some(
                xmlSAX2CDataBlock
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            externalSubset: ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            initialized: 0 as std::ffi::c_uint,
        };
        init
    }
};
#[no_mangle]
#[c2rust::src_loc = "466:17"]
pub static mut docbDefaultSAXHandler: xmlSAXHandlerV1 = unsafe {
    {
        let mut init = _xmlSAXHandlerV1 {
            internalSubset: Some(
                xmlSAX2InternalSubset
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: Some(
                xmlSAX2IsStandalone
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasInternalSubset: Some(
                xmlSAX2HasInternalSubset
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasExternalSubset: Some(
                xmlSAX2HasExternalSubset
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            resolveEntity: Some(
                xmlSAX2ResolveEntity
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> xmlParserInputPtr,
            ),
            getEntity: Some(
                xmlSAX2GetEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: Some(
                xmlSAX2EntityDecl
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        *const xmlChar,
                        *const xmlChar,
                        *mut xmlChar,
                    ) -> (),
            ),
            notationDecl: ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            attributeDecl: ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            elementDecl: ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            unparsedEntityDecl: ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            setDocumentLocator: Some(
                xmlSAX2SetDocumentLocator
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: Some(
                xmlSAX2StartElement
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *mut *const xmlChar,
                    ) -> (),
            ),
            endElement: Some(
                xmlSAX2EndElement
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            reference: Some(
                xmlSAX2Reference
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            characters: Some(
                xmlSAX2Characters
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                xmlSAX2IgnorableWhitespace
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: ::core::mem::transmute::<
                libc::intptr_t,
                processingInstructionSAXFunc,
            >(NULL as libc::intptr_t),
            comment: Some(
                xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                xmlParserWarning
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                xmlParserError
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                xmlSAX2GetParameterEntity
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: ::core::mem::transmute::<libc::intptr_t, cdataBlockSAXFunc>(
                NULL as libc::intptr_t,
            ),
            externalSubset: ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            initialized: 0 as std::ffi::c_uint,
        };
        init
    }
};
#[no_mangle]
#[c2rust::src_loc = "505:1"]
pub unsafe extern "C" fn xmlInitializeGlobalState(mut gs: xmlGlobalStatePtr) {
    if xmlThrDefMutex.is_null() {
        xmlInitGlobals();
    }
    xmlMutexLock(xmlThrDefMutex);
    initdocbDefaultSAXHandler(&mut (*gs).docbDefaultSAXHandler);
    inithtmlDefaultSAXHandler(&mut (*gs).htmlDefaultSAXHandler);
    (*gs).oldXMLWDcompatibility = 0 as std::ffi::c_int;
    (*gs).xmlBufferAllocScheme = xmlBufferAllocSchemeThrDef;
    (*gs).xmlDefaultBufferSize = xmlDefaultBufferSizeThrDef;
    initxmlDefaultSAXHandler(&mut (*gs).xmlDefaultSAXHandler, 1 as std::ffi::c_int);
    (*gs).xmlDefaultSAXLocator.getPublicId =
        Some(xmlSAX2GetPublicId as unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar)
            as Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>;
    (*gs).xmlDefaultSAXLocator.getSystemId =
        Some(xmlSAX2GetSystemId as unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar)
            as Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>;
    (*gs).xmlDefaultSAXLocator.getLineNumber = Some(
        xmlSAX2GetLineNumber as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    )
        as Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    (*gs).xmlDefaultSAXLocator.getColumnNumber = Some(
        xmlSAX2GetColumnNumber as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    )
        as Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    (*gs).xmlDoValidityCheckingDefaultValue = xmlDoValidityCheckingDefaultValueThrDef;
    (*gs).xmlFree = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>,
        xmlFreeFunc,
    >(Some(
        free as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
    ));
    (*gs).xmlMalloc = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>,
        xmlMallocFunc,
    >(Some(
        malloc as unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void,
    ));
    (*gs).xmlMallocAtomic = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>,
        xmlMallocFunc,
    >(Some(
        malloc as unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void,
    ));
    (*gs).xmlRealloc = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>,
        xmlReallocFunc,
    >(Some(
        realloc as unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void,
    ));
    (*gs).xmlMemStrdup = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*const xmlChar) -> *mut xmlChar>,
        xmlStrdupFunc,
    >(Some(
        xmlStrdup as unsafe extern "C" fn(*const xmlChar) -> *mut xmlChar,
    ));
    (*gs).xmlGetWarningsDefaultValue = xmlGetWarningsDefaultValueThrDef;
    (*gs).xmlIndentTreeOutput = xmlIndentTreeOutputThrDef;
    (*gs).xmlTreeIndentString = xmlTreeIndentStringThrDef;
    (*gs).xmlKeepBlanksDefaultValue = xmlKeepBlanksDefaultValueThrDef;
    (*gs).xmlLineNumbersDefaultValue = xmlLineNumbersDefaultValueThrDef;
    (*gs).xmlLoadExtDtdDefaultValue = xmlLoadExtDtdDefaultValueThrDef;
    (*gs).xmlParserDebugEntities = xmlParserDebugEntitiesThrDef;
    (*gs).xmlParserVersion = LIBXML_VERSION_STRING.as_ptr();
    (*gs).xmlPedanticParserDefaultValue = xmlPedanticParserDefaultValueThrDef;
    (*gs).xmlSaveNoEmptyTags = xmlSaveNoEmptyTagsThrDef;
    (*gs).xmlSubstituteEntitiesDefaultValue = xmlSubstituteEntitiesDefaultValueThrDef;
    (*gs).xmlGenericError = xmlGenericErrorThrDef;
    (*gs).xmlStructuredError = xmlStructuredErrorThrDef;
    (*gs).xmlGenericErrorContext = xmlGenericErrorContextThrDef;
    (*gs).xmlStructuredErrorContext = xmlStructuredErrorContextThrDef;
    (*gs).xmlRegisterNodeDefaultValue = xmlRegisterNodeDefaultValueThrDef;
    (*gs).xmlDeregisterNodeDefaultValue = xmlDeregisterNodeDefaultValueThrDef;
    (*gs).xmlParserInputBufferCreateFilenameValue = xmlParserInputBufferCreateFilenameValueThrDef;
    (*gs).xmlOutputBufferCreateFilenameValue = xmlOutputBufferCreateFilenameValueThrDef;
    memset(
        &mut (*gs).xmlLastError as *mut xmlError as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlError>() as size_t,
    );
    xmlMutexUnlock(xmlThrDefMutex);
}
#[no_mangle]
#[c2rust::src_loc = "584:1"]
pub unsafe extern "C" fn xmlThrDefSetGenericErrorFunc(
    mut ctx: *mut std::ffi::c_void,
    mut handler: xmlGenericErrorFunc,
) {
    xmlMutexLock(xmlThrDefMutex);
    xmlGenericErrorContextThrDef = ctx;
    if handler.is_some() {
        xmlGenericErrorThrDef = handler;
    } else {
        xmlGenericErrorThrDef = Some(
            xmlGenericErrorDefaultFunc
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlGenericErrorFunc;
    }
    xmlMutexUnlock(xmlThrDefMutex);
}
#[no_mangle]
#[c2rust::src_loc = "595:1"]
pub unsafe extern "C" fn xmlThrDefSetStructuredErrorFunc(
    mut ctx: *mut std::ffi::c_void,
    mut handler: xmlStructuredErrorFunc,
) {
    xmlMutexLock(xmlThrDefMutex);
    xmlStructuredErrorContextThrDef = ctx;
    xmlStructuredErrorThrDef = handler;
    xmlMutexUnlock(xmlThrDefMutex);
}
#[no_mangle]
#[c2rust::src_loc = "611:1"]
pub unsafe extern "C" fn xmlRegisterNodeDefault(
    mut func: xmlRegisterNodeFunc,
) -> xmlRegisterNodeFunc {
    let mut old: xmlRegisterNodeFunc = xmlRegisterNodeDefaultValue;
    __xmlRegisterCallbacks = 1 as std::ffi::c_int;
    xmlRegisterNodeDefaultValue = func;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "621:1"]
pub unsafe extern "C" fn xmlThrDefRegisterNodeDefault(
    mut func: xmlRegisterNodeFunc,
) -> xmlRegisterNodeFunc {
    let mut old: xmlRegisterNodeFunc = None;
    xmlMutexLock(xmlThrDefMutex);
    old = xmlRegisterNodeDefaultValueThrDef;
    __xmlRegisterCallbacks = 1 as std::ffi::c_int;
    xmlRegisterNodeDefaultValueThrDef = func;
    xmlMutexUnlock(xmlThrDefMutex);
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "644:1"]
pub unsafe extern "C" fn xmlDeregisterNodeDefault(
    mut func: xmlDeregisterNodeFunc,
) -> xmlDeregisterNodeFunc {
    let mut old: xmlDeregisterNodeFunc = xmlDeregisterNodeDefaultValue;
    __xmlRegisterCallbacks = 1 as std::ffi::c_int;
    xmlDeregisterNodeDefaultValue = func;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "654:1"]
pub unsafe extern "C" fn xmlThrDefDeregisterNodeDefault(
    mut func: xmlDeregisterNodeFunc,
) -> xmlDeregisterNodeFunc {
    let mut old: xmlDeregisterNodeFunc = None;
    xmlMutexLock(xmlThrDefMutex);
    old = xmlDeregisterNodeDefaultValueThrDef;
    __xmlRegisterCallbacks = 1 as std::ffi::c_int;
    xmlDeregisterNodeDefaultValueThrDef = func;
    xmlMutexUnlock(xmlThrDefMutex);
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "669:1"]
pub unsafe extern "C" fn xmlThrDefParserInputBufferCreateFilenameDefault(
    mut func: xmlParserInputBufferCreateFilenameFunc,
) -> xmlParserInputBufferCreateFilenameFunc {
    let mut old: xmlParserInputBufferCreateFilenameFunc = None;
    xmlMutexLock(xmlThrDefMutex);
    old = xmlParserInputBufferCreateFilenameValueThrDef;
    if old.is_none() {
        old = Some(
            __xmlParserInputBufferCreateFilename
                as unsafe extern "C" fn(
                    *const std::ffi::c_char,
                    xmlCharEncoding,
                ) -> xmlParserInputBufferPtr,
        ) as xmlParserInputBufferCreateFilenameFunc;
    }
    xmlParserInputBufferCreateFilenameValueThrDef = func;
    xmlMutexUnlock(xmlThrDefMutex);
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "686:1"]
pub unsafe extern "C" fn xmlThrDefOutputBufferCreateFilenameDefault(
    mut func: xmlOutputBufferCreateFilenameFunc,
) -> xmlOutputBufferCreateFilenameFunc {
    let mut old: xmlOutputBufferCreateFilenameFunc = None;
    xmlMutexLock(xmlThrDefMutex);
    old = xmlOutputBufferCreateFilenameValueThrDef;
    if old.is_none() {
        old = Some(
            __xmlOutputBufferCreateFilename
                as unsafe extern "C" fn(
                    *const std::ffi::c_char,
                    xmlCharEncodingHandlerPtr,
                    std::ffi::c_int,
                ) -> xmlOutputBufferPtr,
        ) as xmlOutputBufferCreateFilenameFunc;
    }
    xmlOutputBufferCreateFilenameValueThrDef = func;
    xmlMutexUnlock(xmlThrDefMutex);
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "706:1"]
pub unsafe extern "C" fn __docbDefaultSAXHandler() -> *mut xmlSAXHandlerV1 {
    if xmlIsMainThread() != 0 {
        return &mut docbDefaultSAXHandler;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .docbDefaultSAXHandler;
    };
}
#[no_mangle]
#[c2rust::src_loc = "717:1"]
pub unsafe extern "C" fn __htmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1 {
    if xmlIsMainThread() != 0 {
        return &mut htmlDefaultSAXHandler;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .htmlDefaultSAXHandler;
    };
}
#[no_mangle]
#[c2rust::src_loc = "727:1"]
pub unsafe extern "C" fn __xmlLastError() -> *mut xmlError {
    if xmlIsMainThread() != 0 {
        return &mut xmlLastError;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlLastError;
    };
}
#[no_mangle]
#[c2rust::src_loc = "795:1"]
pub unsafe extern "C" fn __oldXMLWDcompatibility() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut oldXMLWDcompatibility;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .oldXMLWDcompatibility;
    };
}
#[no_mangle]
#[c2rust::src_loc = "804:1"]
pub unsafe extern "C" fn __xmlBufferAllocScheme() -> *mut xmlBufferAllocationScheme {
    if xmlIsMainThread() != 0 {
        return &mut xmlBufferAllocScheme;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlBufferAllocScheme;
    };
}
#[no_mangle]
#[c2rust::src_loc = "811:1"]
pub unsafe extern "C" fn xmlThrDefBufferAllocScheme(
    mut v: xmlBufferAllocationScheme,
) -> xmlBufferAllocationScheme {
    let mut ret: xmlBufferAllocationScheme = XML_BUFFER_ALLOC_DOUBLEIT;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlBufferAllocSchemeThrDef;
    xmlBufferAllocSchemeThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "821:1"]
pub unsafe extern "C" fn __xmlDefaultBufferSize() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlDefaultBufferSize;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlDefaultBufferSize;
    };
}
#[no_mangle]
#[c2rust::src_loc = "828:1"]
pub unsafe extern "C" fn xmlThrDefDefaultBufferSize(mut v: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlDefaultBufferSizeThrDef;
    xmlDefaultBufferSizeThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "839:1"]
pub unsafe extern "C" fn __xmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1 {
    if xmlIsMainThread() != 0 {
        return &mut xmlDefaultSAXHandler;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlDefaultSAXHandler;
    };
}
#[no_mangle]
#[c2rust::src_loc = "849:1"]
pub unsafe extern "C" fn __xmlDefaultSAXLocator() -> *mut xmlSAXLocator {
    if xmlIsMainThread() != 0 {
        return &mut xmlDefaultSAXLocator;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlDefaultSAXLocator;
    };
}
#[no_mangle]
#[c2rust::src_loc = "858:1"]
pub unsafe extern "C" fn __xmlDoValidityCheckingDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlDoValidityCheckingDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlDoValidityCheckingDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "865:1"]
pub unsafe extern "C" fn xmlThrDefDoValidityCheckingDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlDoValidityCheckingDefaultValueThrDef;
    xmlDoValidityCheckingDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "875:1"]
pub unsafe extern "C" fn __xmlGenericError() -> *mut xmlGenericErrorFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlGenericError;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlGenericError;
    };
}
#[no_mangle]
#[c2rust::src_loc = "884:1"]
pub unsafe extern "C" fn __xmlStructuredError() -> *mut xmlStructuredErrorFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlStructuredError;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlStructuredError;
    };
}
#[no_mangle]
#[c2rust::src_loc = "893:1"]
pub unsafe extern "C" fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void {
    if xmlIsMainThread() != 0 {
        return &mut xmlGenericErrorContext;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlGenericErrorContext;
    };
}
#[no_mangle]
#[c2rust::src_loc = "902:1"]
pub unsafe extern "C" fn __xmlStructuredErrorContext() -> *mut *mut std::ffi::c_void {
    if xmlIsMainThread() != 0 {
        return &mut xmlStructuredErrorContext;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlStructuredErrorContext;
    };
}
#[no_mangle]
#[c2rust::src_loc = "911:1"]
pub unsafe extern "C" fn __xmlGetWarningsDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlGetWarningsDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlGetWarningsDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "918:1"]
pub unsafe extern "C" fn xmlThrDefGetWarningsDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlGetWarningsDefaultValueThrDef;
    xmlGetWarningsDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "928:1"]
pub unsafe extern "C" fn __xmlIndentTreeOutput() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlIndentTreeOutput;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlIndentTreeOutput;
    };
}
#[no_mangle]
#[c2rust::src_loc = "935:1"]
pub unsafe extern "C" fn xmlThrDefIndentTreeOutput(mut v: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlIndentTreeOutputThrDef;
    xmlIndentTreeOutputThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "945:1"]
pub unsafe extern "C" fn __xmlTreeIndentString() -> *mut *const std::ffi::c_char {
    if xmlIsMainThread() != 0 {
        return &mut xmlTreeIndentString;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlTreeIndentString;
    };
}
#[no_mangle]
#[c2rust::src_loc = "952:1"]
pub unsafe extern "C" fn xmlThrDefTreeIndentString(
    mut v: *const std::ffi::c_char,
) -> *const std::ffi::c_char {
    let mut ret: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlTreeIndentStringThrDef;
    xmlTreeIndentStringThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "962:1"]
pub unsafe extern "C" fn __xmlKeepBlanksDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlKeepBlanksDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlKeepBlanksDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "969:1"]
pub unsafe extern "C" fn xmlThrDefKeepBlanksDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlKeepBlanksDefaultValueThrDef;
    xmlKeepBlanksDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "979:1"]
pub unsafe extern "C" fn __xmlLineNumbersDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlLineNumbersDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlLineNumbersDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "986:1"]
pub unsafe extern "C" fn xmlThrDefLineNumbersDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlLineNumbersDefaultValueThrDef;
    xmlLineNumbersDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "996:1"]
pub unsafe extern "C" fn __xmlLoadExtDtdDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlLoadExtDtdDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlLoadExtDtdDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1003:1"]
pub unsafe extern "C" fn xmlThrDefLoadExtDtdDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlLoadExtDtdDefaultValueThrDef;
    xmlLoadExtDtdDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1013:1"]
pub unsafe extern "C" fn __xmlParserDebugEntities() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlParserDebugEntities;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlParserDebugEntities;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1020:1"]
pub unsafe extern "C" fn xmlThrDefParserDebugEntities(mut v: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlParserDebugEntitiesThrDef;
    xmlParserDebugEntitiesThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1030:1"]
pub unsafe extern "C" fn __xmlParserVersion() -> *mut *const std::ffi::c_char {
    if xmlIsMainThread() != 0 {
        return &mut xmlParserVersion;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlParserVersion;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1039:1"]
pub unsafe extern "C" fn __xmlPedanticParserDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlPedanticParserDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlPedanticParserDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1046:1"]
pub unsafe extern "C" fn xmlThrDefPedanticParserDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlPedanticParserDefaultValueThrDef;
    xmlPedanticParserDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1056:1"]
pub unsafe extern "C" fn __xmlSaveNoEmptyTags() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlSaveNoEmptyTags;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlSaveNoEmptyTags;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1063:1"]
pub unsafe extern "C" fn xmlThrDefSaveNoEmptyTags(mut v: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlSaveNoEmptyTagsThrDef;
    xmlSaveNoEmptyTagsThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1073:1"]
pub unsafe extern "C" fn __xmlSubstituteEntitiesDefaultValue() -> *mut std::ffi::c_int {
    if xmlIsMainThread() != 0 {
        return &mut xmlSubstituteEntitiesDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlSubstituteEntitiesDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1080:1"]
pub unsafe extern "C" fn xmlThrDefSubstituteEntitiesDefaultValue(
    mut v: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    xmlMutexLock(xmlThrDefMutex);
    ret = xmlSubstituteEntitiesDefaultValueThrDef;
    xmlSubstituteEntitiesDefaultValueThrDef = v;
    xmlMutexUnlock(xmlThrDefMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1090:1"]
pub unsafe extern "C" fn __xmlRegisterNodeDefaultValue() -> *mut xmlRegisterNodeFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlRegisterNodeDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlRegisterNodeDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1099:1"]
pub unsafe extern "C" fn __xmlDeregisterNodeDefaultValue() -> *mut xmlDeregisterNodeFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlDeregisterNodeDefaultValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlDeregisterNodeDefaultValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1108:1"]
pub unsafe extern "C" fn __xmlParserInputBufferCreateFilenameValue(
) -> *mut xmlParserInputBufferCreateFilenameFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlParserInputBufferCreateFilenameValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlParserInputBufferCreateFilenameValue;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1117:1"]
pub unsafe extern "C" fn __xmlOutputBufferCreateFilenameValue(
) -> *mut xmlOutputBufferCreateFilenameFunc {
    if xmlIsMainThread() != 0 {
        return &mut xmlOutputBufferCreateFilenameValue;
    } else {
        return &mut (*(xmlGetGlobalState as unsafe extern "C" fn() -> xmlGlobalStatePtr)())
            .xmlOutputBufferCreateFilenameValue;
    };
}
