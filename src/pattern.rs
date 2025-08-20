use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:27"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:27"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:30"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:30"]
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
    use super::encoding_h::xmlCharEncodingHandlerPtr;
    use super::tree_h::xmlBufPtr;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:30"]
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
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:30"]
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
    use super::iconv_h::iconv_t;
}
#[c2rust::header_src = "/usr/include/iconv.h:30"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:30"]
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
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:30"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:30"]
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
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:30"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:30"]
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
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:30"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:30"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:35"]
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/pattern.h:36"]
pub mod pattern_h {
    #[c2rust::src_loc = "29:1"]
    pub type xmlPattern = _xmlPattern;
    #[c2rust::src_loc = "30:1"]
    pub type xmlPatternPtr = *mut xmlPattern;
    #[c2rust::src_loc = "39:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "43:5"]
    pub const XML_PATTERN_XSFIELD: C2RustUnnamed = 4;
    #[c2rust::src_loc = "42:5"]
    pub const XML_PATTERN_XSSEL: C2RustUnnamed = 2;
    #[c2rust::src_loc = "41:5"]
    pub const XML_PATTERN_XPATH: C2RustUnnamed = 1;
    #[c2rust::src_loc = "40:5"]
    pub const XML_PATTERN_DEFAULT: C2RustUnnamed = 0;
    #[c2rust::src_loc = "62:1"]
    pub type xmlStreamCtxt = _xmlStreamCtxt;
    #[c2rust::src_loc = "63:1"]
    pub type xmlStreamCtxtPtr = *mut xmlStreamCtxt;
    use super::{_xmlPattern, _xmlStreamCtxt};
}
#[c2rust::header_src = "/usr/include/string.h:29"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:30"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:35"]
pub mod parserInternals_h {
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "554:11"]
        pub fn xmlStringCurrentChar(
            ctxt: xmlParserCtxtPtr,
            cur: *const xmlChar,
            len: *mut std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
pub use self::__stddef_size_t_h::size_t;
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
};
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictFree, xmlDictLookup, xmlDictPtr, xmlDictReference,
};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{xmlFree, xmlMalloc, xmlRealloc};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
use self::parserInternals_h::xmlStringCurrentChar;
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlParserInputDeallocate, xmlParserInputState,
    xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, XML_PARSER_ATTRIBUTE_VALUE,
    XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT, XML_PARSER_DTD,
    XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF,
    XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI, XML_PARSER_PROLOG,
    XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL,
    XML_PARSE_DOM, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_SAX,
    XML_PARSE_UNKNOWN,
};
pub use self::pattern_h::{
    xmlPattern, xmlPatternPtr, xmlStreamCtxt, xmlStreamCtxtPtr, C2RustUnnamed, XML_PATTERN_DEFAULT,
    XML_PATTERN_XPATH, XML_PATTERN_XSFIELD, XML_PATTERN_XSSEL,
};
use self::string_h::memset;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufPtr, xmlDoc, xmlDocPtr, xmlElementContent,
    xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsType,
    xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr,
    xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS,
    XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidState, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xmlIO_h::{_xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlStructuredErrorFunc, XML_ERR_ERROR,
    XML_ERR_FATAL, XML_ERR_NONE, XML_ERR_WARNING,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrdup, xmlStrndup};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "164:8"]
pub struct _xmlPattern {
    pub data: *mut std::ffi::c_void,
    pub dict: xmlDictPtr,
    pub next: *mut _xmlPattern,
    pub pattern: *const xmlChar,
    pub flags: std::ffi::c_int,
    pub nbStep: std::ffi::c_int,
    pub maxStep: std::ffi::c_int,
    pub steps: xmlStepOpPtr,
    pub stream: xmlStreamCompPtr,
}
#[c2rust::src_loc = "99:1"]
pub type xmlStreamCompPtr = *mut xmlStreamComp;
#[c2rust::src_loc = "98:1"]
pub type xmlStreamComp = _xmlStreamComp;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "100:8"]
pub struct _xmlStreamComp {
    pub dict: *mut xmlDict,
    pub nbStep: std::ffi::c_int,
    pub maxStep: std::ffi::c_int,
    pub steps: xmlStreamStepPtr,
    pub flags: std::ffi::c_int,
}
#[c2rust::src_loc = "90:1"]
pub type xmlStreamStepPtr = *mut xmlStreamStep;
#[c2rust::src_loc = "89:1"]
pub type xmlStreamStep = _xmlStreamStep;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "91:8"]
pub struct _xmlStreamStep {
    pub flags: std::ffi::c_int,
    pub name: *const xmlChar,
    pub ns: *const xmlChar,
    pub nodeType: std::ffi::c_int,
}
#[c2rust::src_loc = "154:1"]
pub type xmlStepOpPtr = *mut xmlStepOp;
#[c2rust::src_loc = "153:1"]
pub type xmlStepOp = _xmlStepOp;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "155:8"]
pub struct _xmlStepOp {
    pub op: xmlPatOp,
    pub value: *const xmlChar,
    pub value2: *const xmlChar,
}
#[c2rust::src_loc = "125:9"]
pub type xmlPatOp = std::ffi::c_uint;
#[c2rust::src_loc = "134:5"]
pub const XML_OP_ALL: xmlPatOp = 8;
#[c2rust::src_loc = "133:5"]
pub const XML_OP_NS: xmlPatOp = 7;
#[c2rust::src_loc = "132:5"]
pub const XML_OP_ANCESTOR: xmlPatOp = 6;
#[c2rust::src_loc = "131:5"]
pub const XML_OP_PARENT: xmlPatOp = 5;
#[c2rust::src_loc = "130:5"]
pub const XML_OP_ATTR: xmlPatOp = 4;
#[c2rust::src_loc = "129:5"]
pub const XML_OP_CHILD: xmlPatOp = 3;
#[c2rust::src_loc = "128:5"]
pub const XML_OP_ELEM: xmlPatOp = 2;
#[c2rust::src_loc = "127:5"]
pub const XML_OP_ROOT: xmlPatOp = 1;
#[c2rust::src_loc = "126:5"]
pub const XML_OP_END: xmlPatOp = 0;
#[c2rust::src_loc = "177:1"]
pub type xmlPatParserContextPtr = *mut xmlPatParserContext;
#[c2rust::src_loc = "176:1"]
pub type xmlPatParserContext = _xmlPatParserContext;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "178:8"]
pub struct _xmlPatParserContext {
    pub cur: *const xmlChar,
    pub base: *const xmlChar,
    pub error: std::ffi::c_int,
    pub dict: xmlDictPtr,
    pub comp: xmlPatternPtr,
    pub elem: xmlNodePtr,
    pub namespaces: *mut *const xmlChar,
    pub nb_namespaces: std::ffi::c_int,
}
#[c2rust::src_loc = "139:1"]
pub type xmlStepStatePtr = *mut xmlStepState;
#[c2rust::src_loc = "138:1"]
pub type xmlStepState = _xmlStepState;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "140:8"]
pub struct _xmlStepState {
    pub step: std::ffi::c_int,
    pub node: xmlNodePtr,
}
#[c2rust::src_loc = "145:1"]
pub type xmlStepStates = _xmlStepStates;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "147:8"]
pub struct _xmlStepStates {
    pub nbstates: std::ffi::c_int,
    pub maxstates: std::ffi::c_int,
    pub states: xmlStepStatePtr,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "108:8"]
pub struct _xmlStreamCtxt {
    pub next: *mut _xmlStreamCtxt,
    pub comp: xmlStreamCompPtr,
    pub nbState: std::ffi::c_int,
    pub maxState: std::ffi::c_int,
    pub level: std::ffi::c_int,
    pub states: *mut std::ffi::c_int,
    pub flags: std::ffi::c_int,
    pub blockLevel: std::ffi::c_int,
}
#[c2rust::src_loc = "48:9"]
pub const XML_STREAM_STEP_DESC: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "49:9"]
pub const XML_STREAM_STEP_FINAL: std::ffi::c_int = 2 as std::ffi::c_int;
#[c2rust::src_loc = "50:9"]
pub const XML_STREAM_STEP_ROOT: std::ffi::c_int = 4 as std::ffi::c_int;
#[c2rust::src_loc = "51:9"]
pub const XML_STREAM_STEP_ATTR: std::ffi::c_int = 8 as std::ffi::c_int;
#[c2rust::src_loc = "52:9"]
pub const XML_STREAM_STEP_NODE: std::ffi::c_int = 16 as std::ffi::c_int;
#[c2rust::src_loc = "53:9"]
pub const XML_STREAM_STEP_IN_SET: std::ffi::c_int = 32 as std::ffi::c_int;
#[c2rust::src_loc = "69:9"]
pub const XML_STREAM_ANY_NODE: std::ffi::c_int = 100 as std::ffi::c_int;
#[c2rust::src_loc = "202:1"]
unsafe extern "C" fn xmlNewPattern() -> xmlPatternPtr {
    let mut cur: xmlPatternPtr = 0 as *mut xmlPattern;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlPattern>() as size_t
    ) as xmlPatternPtr;
    if cur.is_null() {
        return 0 as xmlPatternPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlPattern>() as size_t,
    );
    (*cur).maxStep = 10 as std::ffi::c_int;
    (*cur).steps = xmlMalloc.expect("non-null function pointer")(
        ((*cur).maxStep as size_t).wrapping_mul(::core::mem::size_of::<xmlStepOp>() as size_t),
    ) as xmlStepOpPtr;
    if ((*cur).steps).is_null() {
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        return 0 as xmlPatternPtr;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "230:1"]
pub unsafe extern "C" fn xmlFreePattern(mut comp: xmlPatternPtr) {
    xmlFreePatternList(comp);
}
#[c2rust::src_loc = "235:1"]
unsafe extern "C" fn xmlFreePatternInternal(mut comp: xmlPatternPtr) {
    let mut op: xmlStepOpPtr = 0 as *mut xmlStepOp;
    let mut i: std::ffi::c_int = 0;
    if comp.is_null() {
        return;
    }
    if !((*comp).stream).is_null() {
        xmlFreeStreamComp((*comp).stream);
    }
    if !((*comp).pattern).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*comp).pattern as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    if !((*comp).steps).is_null() {
        if ((*comp).dict).is_null() {
            i = 0 as std::ffi::c_int;
            while i < (*comp).nbStep {
                op = &mut *((*comp).steps).offset(i as isize) as *mut xmlStepOp as xmlStepOpPtr;
                if !((*op).value).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*op).value as *mut xmlChar as *mut std::ffi::c_void,
                    );
                }
                if !((*op).value2).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*op).value2 as *mut xmlChar as *mut std::ffi::c_void,
                    );
                }
                i += 1;
                i;
            }
        }
        xmlFree.expect("non-null function pointer")((*comp).steps as *mut std::ffi::c_void);
    }
    if !((*comp).dict).is_null() {
        xmlDictFree((*comp).dict);
    }
    memset(
        comp as *mut std::ffi::c_void,
        -(1 as std::ffi::c_int),
        ::core::mem::size_of::<xmlPattern>() as size_t,
    );
    xmlFree.expect("non-null function pointer")(comp as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "271:1"]
pub unsafe extern "C" fn xmlFreePatternList(mut comp: xmlPatternPtr) {
    let mut cur: xmlPatternPtr = 0 as *mut xmlPattern;
    while !comp.is_null() {
        cur = comp;
        comp = (*comp).next as xmlPatternPtr;
        (*cur).next = 0 as *mut _xmlPattern;
        xmlFreePatternInternal(cur);
    }
}
#[c2rust::src_loc = "294:1"]
unsafe extern "C" fn xmlNewPatParserContext(
    mut pattern: *const xmlChar,
    mut dict: xmlDictPtr,
    mut namespaces: *mut *const xmlChar,
) -> xmlPatParserContextPtr {
    let mut cur: xmlPatParserContextPtr = 0 as *mut xmlPatParserContext;
    if pattern.is_null() {
        return 0 as xmlPatParserContextPtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlPatParserContext>() as size_t,
    ) as xmlPatParserContextPtr;
    if cur.is_null() {
        return 0 as xmlPatParserContextPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlPatParserContext>() as size_t,
    );
    (*cur).dict = dict;
    (*cur).cur = pattern;
    (*cur).base = pattern;
    if !namespaces.is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while !(*namespaces.offset((2 as std::ffi::c_int * i) as isize)).is_null() {
            i += 1;
            i;
        }
        (*cur).nb_namespaces = i;
    } else {
        (*cur).nb_namespaces = 0 as std::ffi::c_int;
    }
    (*cur).namespaces = namespaces;
    return cur;
}
#[c2rust::src_loc = "330:1"]
unsafe extern "C" fn xmlFreePatParserContext(mut ctxt: xmlPatParserContextPtr) {
    if ctxt.is_null() {
        return;
    }
    memset(
        ctxt as *mut std::ffi::c_void,
        -(1 as std::ffi::c_int),
        ::core::mem::size_of::<xmlPatParserContext>() as size_t,
    );
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "349:1"]
unsafe extern "C" fn xmlPatternAdd(
    mut ctxt: xmlPatParserContextPtr,
    mut comp: xmlPatternPtr,
    mut op: xmlPatOp,
    mut value: *mut xmlChar,
    mut value2: *mut xmlChar,
) -> std::ffi::c_int {
    if (*comp).nbStep >= (*comp).maxStep {
        let mut temp: xmlStepOpPtr = 0 as *mut xmlStepOp;
        temp = xmlRealloc.expect("non-null function pointer")(
            (*comp).steps as *mut std::ffi::c_void,
            (((*comp).maxStep * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlStepOp>() as size_t),
        ) as xmlStepOpPtr;
        if temp.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*comp).steps = temp;
        (*comp).maxStep *= 2 as std::ffi::c_int;
    }
    (*((*comp).steps).offset((*comp).nbStep as isize)).op = op;
    let ref mut fresh0 = (*((*comp).steps).offset((*comp).nbStep as isize)).value;
    *fresh0 = value;
    let ref mut fresh1 = (*((*comp).steps).offset((*comp).nbStep as isize)).value2;
    *fresh1 = value2;
    (*comp).nbStep += 1;
    (*comp).nbStep;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "410:1"]
unsafe extern "C" fn xmlReversePattern(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    if (*comp).nbStep > 0 as std::ffi::c_int
        && (*((*comp).steps).offset(0 as std::ffi::c_int as isize)).op as std::ffi::c_uint
            == XML_OP_ANCESTOR as std::ffi::c_int as std::ffi::c_uint
    {
        i = 0 as std::ffi::c_int;
        j = 1 as std::ffi::c_int;
        while j < (*comp).nbStep {
            let ref mut fresh2 = (*((*comp).steps).offset(i as isize)).value;
            *fresh2 = (*((*comp).steps).offset(j as isize)).value;
            let ref mut fresh3 = (*((*comp).steps).offset(i as isize)).value2;
            *fresh3 = (*((*comp).steps).offset(j as isize)).value2;
            (*((*comp).steps).offset(i as isize)).op = (*((*comp).steps).offset(j as isize)).op;
            i += 1;
            i;
            j += 1;
            j;
        }
        (*comp).nbStep -= 1;
        (*comp).nbStep;
    }
    if (*comp).nbStep >= (*comp).maxStep {
        let mut temp: xmlStepOpPtr = 0 as *mut xmlStepOp;
        temp = xmlRealloc.expect("non-null function pointer")(
            (*comp).steps as *mut std::ffi::c_void,
            (((*comp).maxStep * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlStepOp>() as size_t),
        ) as xmlStepOpPtr;
        if temp.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*comp).steps = temp;
        (*comp).maxStep *= 2 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_int;
    j = (*comp).nbStep - 1 as std::ffi::c_int;
    while j > i {
        let mut tmp: *const xmlChar = 0 as *const xmlChar;
        let mut op: xmlPatOp = XML_OP_END;
        tmp = (*((*comp).steps).offset(i as isize)).value;
        let ref mut fresh4 = (*((*comp).steps).offset(i as isize)).value;
        *fresh4 = (*((*comp).steps).offset(j as isize)).value;
        let ref mut fresh5 = (*((*comp).steps).offset(j as isize)).value;
        *fresh5 = tmp;
        tmp = (*((*comp).steps).offset(i as isize)).value2;
        let ref mut fresh6 = (*((*comp).steps).offset(i as isize)).value2;
        *fresh6 = (*((*comp).steps).offset(j as isize)).value2;
        let ref mut fresh7 = (*((*comp).steps).offset(j as isize)).value2;
        *fresh7 = tmp;
        op = (*((*comp).steps).offset(i as isize)).op;
        (*((*comp).steps).offset(i as isize)).op = (*((*comp).steps).offset(j as isize)).op;
        (*((*comp).steps).offset(j as isize)).op = op;
        j -= 1;
        j;
        i += 1;
        i;
    }
    let ref mut fresh8 = (*((*comp).steps).offset((*comp).nbStep as isize)).value;
    *fresh8 = 0 as *const xmlChar;
    let ref mut fresh9 = (*((*comp).steps).offset((*comp).nbStep as isize)).value2;
    *fresh9 = 0 as *const xmlChar;
    let fresh10 = (*comp).nbStep;
    (*comp).nbStep = (*comp).nbStep + 1;
    (*((*comp).steps).offset(fresh10 as isize)).op = XML_OP_END;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "466:1"]
unsafe extern "C" fn xmlPatPushState(
    mut states: *mut xmlStepStates,
    mut step: std::ffi::c_int,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    if ((*states).states).is_null() || (*states).maxstates <= 0 as std::ffi::c_int {
        (*states).maxstates = 4 as std::ffi::c_int;
        (*states).nbstates = 0 as std::ffi::c_int;
        (*states).states = xmlMalloc.expect("non-null function pointer")(
            (4 as size_t).wrapping_mul(::core::mem::size_of::<xmlStepState>() as size_t),
        ) as xmlStepStatePtr;
    } else if (*states).maxstates <= (*states).nbstates {
        let mut tmp: *mut xmlStepState = 0 as *mut xmlStepState;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*states).states as *mut std::ffi::c_void,
            ((2 as std::ffi::c_int * (*states).maxstates) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlStepState>() as size_t),
        ) as xmlStepStatePtr as *mut xmlStepState;
        if tmp.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*states).states = tmp as xmlStepStatePtr;
        (*states).maxstates *= 2 as std::ffi::c_int;
    }
    (*((*states).states).offset((*states).nbstates as isize)).step = step;
    let fresh11 = (*states).nbstates;
    (*states).nbstates = (*states).nbstates + 1;
    let ref mut fresh12 = (*((*states).states).offset(fresh11 as isize)).node;
    *fresh12 = node;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "500:1"]
unsafe extern "C" fn xmlPatMatch(mut comp: xmlPatternPtr, mut node: xmlNodePtr) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut i: std::ffi::c_int = 0;
    let mut step: xmlStepOpPtr = 0 as *mut xmlStepOp;
    let mut states: xmlStepStates = {
        let mut init = _xmlStepStates {
            nbstates: 0 as std::ffi::c_int,
            maxstates: 0 as std::ffi::c_int,
            states: 0 as xmlStepStatePtr,
        };
        init
    };
    if comp.is_null() || node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    i = 0 as std::ffi::c_int;
    while i < (*comp).nbStep {
        step = &mut *((*comp).steps).offset(i as isize) as *mut xmlStepOp as xmlStepOpPtr;
        match (*step).op as std::ffi::c_uint {
            0 => {
                break;
            }
            1 => {
                if (*node).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else {
                    node = (*node).parent as xmlNodePtr;
                    if (*node).type_0 as std::ffi::c_uint
                        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*node).type_0 as std::ffi::c_uint
                            == XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*node).type_0 as std::ffi::c_uint
                            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        current_block = 4644295000439058019;
                    } else {
                        current_block = 3816028241966487238;
                    }
                }
            }
            2 => {
                if (*node).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else if ((*step).value).is_null() {
                    current_block = 4644295000439058019;
                } else if *((*step).value).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    != *((*node).name).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                {
                    current_block = 3816028241966487238;
                } else if xmlStrEqual((*step).value, (*node).name) == 0 {
                    current_block = 3816028241966487238;
                } else if ((*node).ns).is_null() {
                    if !((*step).value2).is_null() {
                        current_block = 3816028241966487238;
                    } else {
                        current_block = 4644295000439058019;
                    }
                } else if !((*(*node).ns).href).is_null() {
                    if ((*step).value2).is_null() {
                        current_block = 3816028241966487238;
                    } else if xmlStrEqual((*step).value2, (*(*node).ns).href) == 0 {
                        current_block = 3816028241966487238;
                    } else {
                        current_block = 4644295000439058019;
                    }
                } else {
                    current_block = 4644295000439058019;
                }
            }
            3 => {
                let mut lst: xmlNodePtr = 0 as *mut xmlNode;
                if (*node).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (*node).type_0 as std::ffi::c_uint
                        != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (*node).type_0 as std::ffi::c_uint
                        != XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (*node).type_0 as std::ffi::c_uint
                        != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else {
                    lst = (*node).children as xmlNodePtr;
                    if !((*step).value).is_null() {
                        while !lst.is_null() {
                            if (*lst).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                                && *((*step).value).offset(0 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    == *((*lst).name).offset(0 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                && xmlStrEqual((*step).value, (*lst).name) != 0
                            {
                                break;
                            }
                            lst = (*lst).next as xmlNodePtr;
                        }
                        if !lst.is_null() {
                            current_block = 4644295000439058019;
                        } else {
                            current_block = 3816028241966487238;
                        }
                    } else {
                        current_block = 3816028241966487238;
                    }
                }
            }
            4 => {
                if (*node).type_0 as std::ffi::c_uint
                    != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else {
                    if !((*step).value).is_null() {
                        if *((*step).value).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            != *((*node).name).offset(0 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                        {
                            current_block = 3816028241966487238;
                        } else if xmlStrEqual((*step).value, (*node).name) == 0 {
                            current_block = 3816028241966487238;
                        } else {
                            current_block = 1118134448028020070;
                        }
                    } else {
                        current_block = 1118134448028020070;
                    }
                    match current_block {
                        3816028241966487238 => {}
                        _ => {
                            if ((*node).ns).is_null() {
                                if !((*step).value2).is_null() {
                                    current_block = 3816028241966487238;
                                } else {
                                    current_block = 4644295000439058019;
                                }
                            } else if !((*step).value2).is_null() {
                                if xmlStrEqual((*step).value2, (*(*node).ns).href) == 0 {
                                    current_block = 3816028241966487238;
                                } else {
                                    current_block = 4644295000439058019;
                                }
                            } else {
                                current_block = 4644295000439058019;
                            }
                        }
                    }
                }
            }
            5 => {
                if (*node).type_0 as std::ffi::c_uint
                    == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else {
                    node = (*node).parent as xmlNodePtr;
                    if node.is_null() {
                        current_block = 3816028241966487238;
                    } else if ((*step).value).is_null() {
                        current_block = 4644295000439058019;
                    } else if *((*step).value).offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        != *((*node).name).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    {
                        current_block = 3816028241966487238;
                    } else if xmlStrEqual((*step).value, (*node).name) == 0 {
                        current_block = 3816028241966487238;
                    } else if ((*node).ns).is_null() {
                        if !((*step).value2).is_null() {
                            current_block = 3816028241966487238;
                        } else {
                            current_block = 4644295000439058019;
                        }
                    } else if !((*(*node).ns).href).is_null() {
                        if ((*step).value2).is_null() {
                            current_block = 3816028241966487238;
                        } else if xmlStrEqual((*step).value2, (*(*node).ns).href) == 0 {
                            current_block = 3816028241966487238;
                        } else {
                            current_block = 4644295000439058019;
                        }
                    } else {
                        current_block = 4644295000439058019;
                    }
                }
            }
            6 => {
                if ((*step).value).is_null() {
                    i += 1;
                    i;
                    step =
                        &mut *((*comp).steps).offset(i as isize) as *mut xmlStepOp as xmlStepOpPtr;
                    if (*step).op as std::ffi::c_uint
                        == XML_OP_ROOT as std::ffi::c_int as std::ffi::c_uint
                    {
                        break;
                    }
                    if (*step).op as std::ffi::c_uint
                        != XML_OP_ELEM as std::ffi::c_int as std::ffi::c_uint
                    {
                        current_block = 3816028241966487238;
                    } else {
                        if ((*step).value).is_null() {
                            return -(1 as std::ffi::c_int);
                        }
                        current_block = 5159818223158340697;
                    }
                } else {
                    current_block = 5159818223158340697;
                }
                match current_block {
                    3816028241966487238 => {}
                    _ => {
                        if node.is_null() {
                            current_block = 3816028241966487238;
                        } else if (*node).type_0 as std::ffi::c_uint
                            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            || (*node).type_0 as std::ffi::c_uint
                                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            || (*node).type_0 as std::ffi::c_uint
                                == XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            || (*node).type_0 as std::ffi::c_uint
                                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                        {
                            current_block = 3816028241966487238;
                        } else {
                            node = (*node).parent as xmlNodePtr;
                            while !node.is_null() {
                                if (*node).type_0 as std::ffi::c_uint
                                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                                    && *((*step).value).offset(0 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        == *((*node).name).offset(0 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                    && xmlStrEqual((*step).value, (*node).name) != 0
                                {
                                    if ((*node).ns).is_null() {
                                        if ((*step).value2).is_null() {
                                            break;
                                        }
                                    } else if !((*(*node).ns).href).is_null() {
                                        if !((*step).value2).is_null()
                                            && xmlStrEqual((*step).value2, (*(*node).ns).href) != 0
                                        {
                                            break;
                                        }
                                    }
                                }
                                node = (*node).parent as xmlNodePtr;
                            }
                            if node.is_null() {
                                current_block = 3816028241966487238;
                            } else {
                                if (*step).op as std::ffi::c_uint
                                    == XML_OP_ANCESTOR as std::ffi::c_int as std::ffi::c_uint
                                {
                                    xmlPatPushState(&mut states, i, node);
                                } else {
                                    xmlPatPushState(&mut states, i - 1 as std::ffi::c_int, node);
                                }
                                current_block = 4644295000439058019;
                            }
                        }
                    }
                }
            }
            7 => {
                if (*node).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else if ((*node).ns).is_null() {
                    if !((*step).value).is_null() {
                        current_block = 3816028241966487238;
                    } else {
                        current_block = 4644295000439058019;
                    }
                } else if !((*(*node).ns).href).is_null() {
                    if ((*step).value).is_null() {
                        current_block = 3816028241966487238;
                    } else if xmlStrEqual((*step).value, (*(*node).ns).href) == 0 {
                        current_block = 3816028241966487238;
                    } else {
                        current_block = 4644295000439058019;
                    }
                } else {
                    current_block = 4644295000439058019;
                }
            }
            8 => {
                if (*node).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 3816028241966487238;
                } else {
                    current_block = 4644295000439058019;
                }
            }
            _ => {
                current_block = 4644295000439058019;
            }
        }
        match current_block {
            4644295000439058019 => {
                i += 1;
                i;
            }
            _ => {
                if (states.states).is_null() {
                    return 0 as std::ffi::c_int;
                }
                if states.nbstates <= 0 as std::ffi::c_int {
                    xmlFree.expect("non-null function pointer")(
                        states.states as *mut std::ffi::c_void,
                    );
                    return 0 as std::ffi::c_int;
                }
                states.nbstates -= 1;
                states.nbstates;
                i = (*(states.states).offset(states.nbstates as isize)).step;
                node = (*(states.states).offset(states.nbstates as isize)).node;
            }
        }
    }
    if !(states.states).is_null() {
        xmlFree.expect("non-null function pointer")(states.states as *mut std::ffi::c_void);
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "824:1"]
unsafe extern "C" fn xmlPatScanName(mut ctxt: xmlPatParserContextPtr) -> *mut xmlChar {
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    q = (*ctxt).cur;
    cur = q;
    val = xmlStringCurrentChar(0 as xmlParserCtxtPtr, cur, &mut len);
    if !((if val < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= val && val <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= val && val <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= val && val <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= val && val <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        xmlCharInRange(val as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= val && val <= 0x9fa5 as std::ffi::c_int
                || val == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= val && val <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0)
        && val != '_' as i32
        && val != ':' as i32
    {
        return 0 as *mut xmlChar;
    }
    while (if val < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= val && val <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= val && val <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= val && val <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= val && val <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        xmlCharInRange(val as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= val && val <= 0x9fa5 as std::ffi::c_int
                || val == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= val && val <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            (0x30 as std::ffi::c_int <= val && val <= 0x39 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsDigitGroup)
        }) != 0
        || val == '.' as i32
        || val == '-' as i32
        || val == '_' as i32
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            (val == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(len as isize);
        val = xmlStringCurrentChar(0 as xmlParserCtxtPtr, cur, &mut len);
    }
    if !((*ctxt).dict).is_null() {
        ret = xmlDictLookup(
            (*ctxt).dict,
            q,
            cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
        ) as *mut xmlChar;
    } else {
        ret = xmlStrndup(q, cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int);
    }
    (*ctxt).cur = cur;
    return ret;
}
#[c2rust::src_loc = "862:1"]
unsafe extern "C" fn xmlPatScanNCName(mut ctxt: xmlPatParserContextPtr) -> *mut xmlChar {
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut val: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    q = (*ctxt).cur;
    cur = q;
    val = xmlStringCurrentChar(0 as xmlParserCtxtPtr, cur, &mut len);
    if !((if val < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= val && val <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= val && val <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= val && val <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= val && val <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        xmlCharInRange(val as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= val && val <= 0x9fa5 as std::ffi::c_int
                || val == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= val && val <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0)
        && val != '_' as i32
    {
        return 0 as *mut xmlChar;
    }
    while (if val < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= val && val <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= val && val <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= val && val <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= val && val <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= val) as std::ffi::c_int
    } else {
        xmlCharInRange(val as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= val && val <= 0x9fa5 as std::ffi::c_int
                || val == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= val && val <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            (0x30 as std::ffi::c_int <= val && val <= 0x39 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsDigitGroup)
        }) != 0
        || val == '.' as i32
        || val == '-' as i32
        || val == '_' as i32
        || (if val < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if val < 0x100 as std::ffi::c_int {
            (val == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(val as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(len as isize);
        val = xmlStringCurrentChar(0 as xmlParserCtxtPtr, cur, &mut len);
    }
    if !((*ctxt).dict).is_null() {
        ret = xmlDictLookup(
            (*ctxt).dict,
            q,
            cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
        ) as *mut xmlChar;
    } else {
        ret = xmlStrndup(q, cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int);
    }
    (*ctxt).cur = cur;
    return ret;
}
#[c2rust::src_loc = "923:1"]
unsafe extern "C" fn xmlCompileAttributeTest(mut ctxt: xmlPatParserContextPtr) {
    let mut current_block: u64;
    let mut token: *mut xmlChar = 0 as *mut xmlChar;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    name = xmlPatScanNCName(ctxt);
    if name.is_null() {
        if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
            if xmlPatternAdd(
                ctxt,
                (*ctxt).comp,
                XML_OP_ATTR,
                0 as *mut xmlChar,
                0 as *mut xmlChar,
            ) != 0
            {
                current_block = 17019657170108864292;
            } else {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                current_block = 3640593987805443782;
            }
        } else {
            (*ctxt).error = 1 as std::ffi::c_int;
            current_block = 3640593987805443782;
        }
        match current_block {
            17019657170108864292 => {}
            _ => return,
        }
    } else {
        if *(*ctxt).cur as std::ffi::c_int == ':' as i32 {
            let mut i: std::ffi::c_int = 0;
            let mut prefix: *mut xmlChar = name;
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            if *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if ((*(*ctxt).comp).dict).is_null() {
                    xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
                }
                (*ctxt).error = 1 as std::ffi::c_int;
                current_block = 17019657170108864292;
            } else {
                token = xmlPatScanName(ctxt);
                if *prefix.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
                    && *prefix.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 'm' as i32
                    && *prefix.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 'l' as i32
                    && *prefix.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                {
                    if !((*(*ctxt).comp).dict).is_null() {
                        URL = xmlDictLookup(
                            (*(*ctxt).comp).dict,
                            b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                as *const std::ffi::c_char
                                as *const xmlChar as *mut xmlChar,
                            -(1 as std::ffi::c_int),
                        ) as *mut xmlChar;
                    } else {
                        URL = xmlStrdup(
                            b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                as *const std::ffi::c_char
                                as *const xmlChar as *mut xmlChar,
                        );
                    }
                    current_block = 2873832966593178012;
                } else {
                    i = 0 as std::ffi::c_int;
                    while i < (*ctxt).nb_namespaces {
                        if xmlStrEqual(
                            *((*ctxt).namespaces)
                                .offset((2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize),
                            prefix,
                        ) != 0
                        {
                            if !((*(*ctxt).comp).dict).is_null() {
                                URL = xmlDictLookup(
                                    (*(*ctxt).comp).dict,
                                    *((*ctxt).namespaces)
                                        .offset((2 as std::ffi::c_int * i) as isize)
                                        as *mut xmlChar,
                                    -(1 as std::ffi::c_int),
                                ) as *mut xmlChar;
                            } else {
                                URL = xmlStrdup(
                                    *((*ctxt).namespaces)
                                        .offset((2 as std::ffi::c_int * i) as isize)
                                        as *mut xmlChar,
                                );
                            }
                            break;
                        } else {
                            i += 1;
                            i;
                        }
                    }
                    if i >= (*ctxt).nb_namespaces {
                        if ((*(*ctxt).comp).dict).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                prefix as *mut std::ffi::c_void,
                            );
                        }
                        (*ctxt).error = 1 as std::ffi::c_int;
                        current_block = 17019657170108864292;
                    } else {
                        current_block = 2873832966593178012;
                    }
                }
                match current_block {
                    17019657170108864292 => {}
                    _ => {
                        if ((*(*ctxt).comp).dict).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                prefix as *mut std::ffi::c_void,
                            );
                        }
                        if token.is_null() {
                            if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                                if xmlPatternAdd(
                                    ctxt,
                                    (*ctxt).comp,
                                    XML_OP_ATTR,
                                    0 as *mut xmlChar,
                                    URL,
                                ) != 0
                                {
                                    current_block = 17019657170108864292;
                                } else {
                                    current_block = 3689906465960840878;
                                }
                            } else {
                                (*ctxt).error = 1 as std::ffi::c_int;
                                current_block = 17019657170108864292;
                            }
                        } else if xmlPatternAdd(ctxt, (*ctxt).comp, XML_OP_ATTR, token, URL) != 0 {
                            current_block = 17019657170108864292;
                        } else {
                            current_block = 3689906465960840878;
                        }
                    }
                }
            }
        } else if xmlPatternAdd(ctxt, (*ctxt).comp, XML_OP_ATTR, name, 0 as *mut xmlChar) != 0 {
            current_block = 17019657170108864292;
        } else {
            current_block = 3689906465960840878;
        }
        match current_block {
            17019657170108864292 => {}
            _ => return,
        }
    }
    if !URL.is_null() {
        if ((*(*ctxt).comp).dict).is_null() {
            xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
        }
    }
    if !token.is_null() {
        if ((*(*ctxt).comp).dict).is_null() {
            xmlFree.expect("non-null function pointer")(token as *mut std::ffi::c_void);
        }
    }
}
#[c2rust::src_loc = "1016:1"]
unsafe extern "C" fn xmlCompileStepPattern(mut ctxt: xmlPatParserContextPtr) {
    let mut current_block: u64;
    let mut token: *mut xmlChar = 0 as *mut xmlChar;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut hasBlanks: std::ffi::c_int = 0 as std::ffi::c_int;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '.' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if !(xmlPatternAdd(
            ctxt,
            (*ctxt).comp,
            XML_OP_ELEM,
            0 as *mut xmlChar,
            0 as *mut xmlChar,
        ) != 0)
        {
            return;
        }
    } else if *(*ctxt).cur as std::ffi::c_int == '@' as i32 {
        if (*(*ctxt).comp).flags & XML_PATTERN_XSSEL as std::ffi::c_int != 0 {
            (*ctxt).error = 1 as std::ffi::c_int;
            return;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        xmlCompileAttributeTest(ctxt);
        if !((*ctxt).error != 0 as std::ffi::c_int) {
            return;
        }
    } else {
        name = xmlPatScanNCName(ctxt);
        if name.is_null() {
            if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                if !(xmlPatternAdd(
                    ctxt,
                    (*ctxt).comp,
                    XML_OP_ALL,
                    0 as *mut xmlChar,
                    0 as *mut xmlChar,
                ) != 0)
                {
                    return;
                }
            } else {
                (*ctxt).error = 1 as std::ffi::c_int;
                return;
            }
        } else {
            if *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                hasBlanks = 1 as std::ffi::c_int;
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
            }
            if *(*ctxt).cur as std::ffi::c_int == ':' as i32 {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                if *(*ctxt).cur as std::ffi::c_int != ':' as i32 {
                    let mut prefix: *mut xmlChar = name;
                    let mut i: std::ffi::c_int = 0;
                    if hasBlanks != 0
                        || (*(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
                    {
                        (*ctxt).error = 1 as std::ffi::c_int;
                        current_block = 11332391748079493964;
                    } else {
                        token = xmlPatScanName(ctxt);
                        if *prefix.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            == 'x' as i32
                            && *prefix.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                == 'm' as i32
                            && *prefix.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                == 'l' as i32
                            && *prefix.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                                == 0 as std::ffi::c_int
                        {
                            if !((*(*ctxt).comp).dict).is_null() {
                                URL = xmlDictLookup(
                                    (*(*ctxt).comp).dict,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar
                                        as *mut xmlChar,
                                    -(1 as std::ffi::c_int),
                                ) as *mut xmlChar;
                            } else {
                                URL = xmlStrdup(
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar
                                        as *mut xmlChar,
                                );
                            }
                            current_block = 1345366029464561491;
                        } else {
                            i = 0 as std::ffi::c_int;
                            while i < (*ctxt).nb_namespaces {
                                if xmlStrEqual(
                                    *((*ctxt).namespaces).offset(
                                        (2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize,
                                    ),
                                    prefix,
                                ) != 0
                                {
                                    if !((*(*ctxt).comp).dict).is_null() {
                                        URL = xmlDictLookup(
                                            (*(*ctxt).comp).dict,
                                            *((*ctxt).namespaces)
                                                .offset((2 as std::ffi::c_int * i) as isize)
                                                as *mut xmlChar,
                                            -(1 as std::ffi::c_int),
                                        )
                                            as *mut xmlChar;
                                    } else {
                                        URL = xmlStrdup(
                                            *((*ctxt).namespaces)
                                                .offset((2 as std::ffi::c_int * i) as isize)
                                                as *mut xmlChar,
                                        );
                                    }
                                    break;
                                } else {
                                    i += 1;
                                    i;
                                }
                            }
                            if i >= (*ctxt).nb_namespaces {
                                (*ctxt).error = 1 as std::ffi::c_int;
                                current_block = 11332391748079493964;
                            } else {
                                current_block = 1345366029464561491;
                            }
                        }
                        match current_block {
                            11332391748079493964 => {}
                            _ => {
                                if ((*(*ctxt).comp).dict).is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        prefix as *mut std::ffi::c_void,
                                    );
                                }
                                name = 0 as *mut xmlChar;
                                if token.is_null() {
                                    if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                                            (*ctxt).cur;
                                        } else {
                                        };
                                        if xmlPatternAdd(
                                            ctxt,
                                            (*ctxt).comp,
                                            XML_OP_NS,
                                            URL,
                                            0 as *mut xmlChar,
                                        ) != 0
                                        {
                                            current_block = 11332391748079493964;
                                        } else {
                                            current_block = 16910810822589621899;
                                        }
                                    } else {
                                        (*ctxt).error = 1 as std::ffi::c_int;
                                        current_block = 11332391748079493964;
                                    }
                                } else if xmlPatternAdd(ctxt, (*ctxt).comp, XML_OP_ELEM, token, URL)
                                    != 0
                                {
                                    current_block = 11332391748079493964;
                                } else {
                                    current_block = 16910810822589621899;
                                }
                            }
                        }
                    }
                } else {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                    if xmlStrEqual(
                        name,
                        b"child\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                    ) != 0
                    {
                        if ((*(*ctxt).comp).dict).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                name as *mut std::ffi::c_void,
                            );
                        }
                        name = xmlPatScanName(ctxt);
                        if name.is_null() {
                            if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                                if !(xmlPatternAdd(
                                    ctxt,
                                    (*ctxt).comp,
                                    XML_OP_ALL,
                                    0 as *mut xmlChar,
                                    0 as *mut xmlChar,
                                ) != 0)
                                {
                                    return;
                                }
                            } else {
                                (*ctxt).error = 1 as std::ffi::c_int;
                            }
                        } else {
                            if *(*ctxt).cur as std::ffi::c_int == ':' as i32 {
                                let mut prefix_0: *mut xmlChar = name;
                                let mut i_0: std::ffi::c_int = 0;
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                                if *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    (*ctxt).error = 1 as std::ffi::c_int;
                                    current_block = 11332391748079493964;
                                } else {
                                    token = xmlPatScanName(ctxt);
                                    if *prefix_0.offset(0 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        == 'x' as i32
                                        && *prefix_0.offset(1 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == 'm' as i32
                                        && *prefix_0.offset(2 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == 'l' as i32
                                        && *prefix_0.offset(3 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == 0 as std::ffi::c_int
                                    {
                                        if !((*(*ctxt).comp).dict).is_null() {
                                            URL = xmlDictLookup(
                                                (*(*ctxt).comp).dict,
                                                b"http://www.w3.org/XML/1998/namespace\0"
                                                    as *const u8
                                                    as *const std::ffi::c_char
                                                    as *const xmlChar
                                                    as *mut xmlChar,
                                                -(1 as std::ffi::c_int),
                                            )
                                                as *mut xmlChar;
                                        } else {
                                            URL = xmlStrdup(
                                                b"http://www.w3.org/XML/1998/namespace\0"
                                                    as *const u8
                                                    as *const std::ffi::c_char
                                                    as *const xmlChar
                                                    as *mut xmlChar,
                                            );
                                        }
                                        current_block = 9505035279996566320;
                                    } else {
                                        i_0 = 0 as std::ffi::c_int;
                                        while i_0 < (*ctxt).nb_namespaces {
                                            if xmlStrEqual(
                                                *((*ctxt).namespaces).offset(
                                                    (2 as std::ffi::c_int * i_0
                                                        + 1 as std::ffi::c_int)
                                                        as isize,
                                                ),
                                                prefix_0,
                                            ) != 0
                                            {
                                                if !((*(*ctxt).comp).dict).is_null() {
                                                    URL = xmlDictLookup(
                                                        (*(*ctxt).comp).dict,
                                                        *((*ctxt).namespaces).offset(
                                                            (2 as std::ffi::c_int * i_0) as isize,
                                                        )
                                                            as *mut xmlChar,
                                                        -(1 as std::ffi::c_int),
                                                    )
                                                        as *mut xmlChar;
                                                } else {
                                                    URL = xmlStrdup(*((*ctxt).namespaces).offset(
                                                        (2 as std::ffi::c_int * i_0) as isize,
                                                    )
                                                        as *mut xmlChar);
                                                }
                                                break;
                                            } else {
                                                i_0 += 1;
                                                i_0;
                                            }
                                        }
                                        if i_0 >= (*ctxt).nb_namespaces {
                                            (*ctxt).error = 1 as std::ffi::c_int;
                                            current_block = 11332391748079493964;
                                        } else {
                                            current_block = 9505035279996566320;
                                        }
                                    }
                                    match current_block {
                                        11332391748079493964 => {}
                                        _ => {
                                            if ((*(*ctxt).comp).dict).is_null() {
                                                xmlFree.expect("non-null function pointer")(
                                                    prefix_0 as *mut std::ffi::c_void,
                                                );
                                            }
                                            name = 0 as *mut xmlChar;
                                            if token.is_null() {
                                                if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                                                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                                                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                                                        (*ctxt).cur;
                                                    } else {
                                                    };
                                                    if xmlPatternAdd(
                                                        ctxt,
                                                        (*ctxt).comp,
                                                        XML_OP_NS,
                                                        URL,
                                                        0 as *mut xmlChar,
                                                    ) != 0
                                                    {
                                                        current_block = 11332391748079493964;
                                                    } else {
                                                        current_block = 5265702136860997526;
                                                    }
                                                } else {
                                                    (*ctxt).error = 1 as std::ffi::c_int;
                                                    current_block = 11332391748079493964;
                                                }
                                            } else if xmlPatternAdd(
                                                ctxt,
                                                (*ctxt).comp,
                                                XML_OP_CHILD,
                                                token,
                                                URL,
                                            ) != 0
                                            {
                                                current_block = 11332391748079493964;
                                            } else {
                                                current_block = 5265702136860997526;
                                            }
                                        }
                                    }
                                }
                            } else if xmlPatternAdd(
                                ctxt,
                                (*ctxt).comp,
                                XML_OP_CHILD,
                                name,
                                0 as *mut xmlChar,
                            ) != 0
                            {
                                current_block = 11332391748079493964;
                            } else {
                                current_block = 5265702136860997526;
                            }
                            match current_block {
                                11332391748079493964 => {}
                                _ => return,
                            }
                        }
                    } else if xmlStrEqual(
                        name,
                        b"attribute\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                    ) != 0
                    {
                        if ((*(*ctxt).comp).dict).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                name as *mut std::ffi::c_void,
                            );
                        }
                        name = 0 as *mut xmlChar;
                        if (*(*ctxt).comp).flags & XML_PATTERN_XSSEL as std::ffi::c_int != 0 {
                            (*ctxt).error = 1 as std::ffi::c_int;
                        } else {
                            xmlCompileAttributeTest(ctxt);
                            if !((*ctxt).error != 0 as std::ffi::c_int) {
                                return;
                            }
                        }
                    } else {
                        (*ctxt).error = 1 as std::ffi::c_int;
                    }
                    current_block = 11332391748079493964;
                }
            } else if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                if !name.is_null() {
                    (*ctxt).error = 1 as std::ffi::c_int;
                    current_block = 11332391748079493964;
                } else {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                    if xmlPatternAdd(ctxt, (*ctxt).comp, XML_OP_ALL, token, 0 as *mut xmlChar) != 0
                    {
                        current_block = 11332391748079493964;
                    } else {
                        current_block = 16910810822589621899;
                    }
                }
            } else if xmlPatternAdd(ctxt, (*ctxt).comp, XML_OP_ELEM, name, 0 as *mut xmlChar) != 0 {
                current_block = 11332391748079493964;
            } else {
                current_block = 16910810822589621899;
            }
            match current_block {
                11332391748079493964 => {}
                _ => return,
            }
        }
    }
    if !URL.is_null() {
        if ((*(*ctxt).comp).dict).is_null() {
            xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
        }
    }
    if !token.is_null() {
        if ((*(*ctxt).comp).dict).is_null() {
            xmlFree.expect("non-null function pointer")(token as *mut std::ffi::c_void);
        }
    }
    if !name.is_null() {
        if ((*(*ctxt).comp).dict).is_null() {
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        }
    }
}
#[c2rust::src_loc = "1235:1"]
unsafe extern "C" fn xmlCompilePathPattern(mut ctxt: xmlPatParserContextPtr) {
    let mut current_block: u64;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
        (*(*ctxt).comp).flags |= (1 as std::ffi::c_int) << 8 as std::ffi::c_int;
    } else if *(*ctxt).cur as std::ffi::c_int == '.' as i32
        || (*(*ctxt).comp).flags
            & (XML_PATTERN_XPATH as std::ffi::c_int
                | XML_PATTERN_XSSEL as std::ffi::c_int
                | XML_PATTERN_XSFIELD as std::ffi::c_int)
            != 0
    {
        (*(*ctxt).comp).flags |= (1 as std::ffi::c_int) << 9 as std::ffi::c_int;
    }
    if *(*ctxt).cur as std::ffi::c_int == '/' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
    {
        if xmlPatternAdd(
            ctxt,
            (*ctxt).comp,
            XML_OP_ANCESTOR,
            0 as *mut xmlChar,
            0 as *mut xmlChar,
        ) != 0
        {
            current_block = 7164182851696563206;
        } else {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            current_block = 4808432441040389987;
        }
    } else if *(*ctxt).cur as std::ffi::c_int == '.' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        && *((*ctxt).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
    {
        if xmlPatternAdd(
            ctxt,
            (*ctxt).comp,
            XML_OP_ANCESTOR,
            0 as *mut xmlChar,
            0 as *mut xmlChar,
        ) != 0
        {
            current_block = 7164182851696563206;
        } else {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
            if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                (*ctxt).error = 1 as std::ffi::c_int;
                current_block = 7164182851696563206;
            } else {
                current_block = 4808432441040389987;
            }
        }
    } else {
        current_block = 4808432441040389987;
    }
    match current_block {
        4808432441040389987 => {
            if *(*ctxt).cur as std::ffi::c_int == '@' as i32 {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                xmlCompileAttributeTest(ctxt);
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
                    xmlCompileStepPattern(ctxt);
                    if (*ctxt).error != 0 as std::ffi::c_int {
                        current_block = 7164182851696563206;
                    } else {
                        current_block = 5159818223158340697;
                    }
                } else {
                    current_block = 5159818223158340697;
                }
            } else {
                if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
                    if xmlPatternAdd(
                        ctxt,
                        (*ctxt).comp,
                        XML_OP_ROOT,
                        0 as *mut xmlChar,
                        0 as *mut xmlChar,
                    ) != 0
                    {
                        current_block = 7164182851696563206;
                    } else {
                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                            (*ctxt).cur;
                        } else {
                        };
                        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                        {
                            if *(*ctxt).cur as std::ffi::c_int != 0 {
                                (*ctxt).cur = ((*ctxt).cur).offset(1);
                                (*ctxt).cur;
                            } else {
                            };
                        }
                        if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            (*ctxt).error = 1 as std::ffi::c_int;
                            current_block = 7164182851696563206;
                        } else {
                            current_block = 7828949454673616476;
                        }
                    }
                } else {
                    current_block = 7828949454673616476;
                }
                match current_block {
                    7164182851696563206 => {}
                    _ => {
                        xmlCompileStepPattern(ctxt);
                        if (*ctxt).error != 0 as std::ffi::c_int {
                            current_block = 7164182851696563206;
                        } else {
                            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                            }
                            loop {
                                if !(*(*ctxt).cur as std::ffi::c_int == '/' as i32) {
                                    current_block = 5159818223158340697;
                                    break;
                                }
                                if *((*ctxt).cur).offset(1 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    == '/' as i32
                                {
                                    if xmlPatternAdd(
                                        ctxt,
                                        (*ctxt).comp,
                                        XML_OP_ANCESTOR,
                                        0 as *mut xmlChar,
                                        0 as *mut xmlChar,
                                    ) != 0
                                    {
                                        current_block = 7164182851696563206;
                                        break;
                                    }
                                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                                        (*ctxt).cur;
                                    } else {
                                    };
                                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                                        (*ctxt).cur;
                                    } else {
                                    };
                                    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                            && *(*ctxt).cur as std::ffi::c_int
                                                <= 0xa as std::ffi::c_int
                                        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                    {
                                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                                            (*ctxt).cur;
                                        } else {
                                        };
                                    }
                                    xmlCompileStepPattern(ctxt);
                                    if (*ctxt).error != 0 as std::ffi::c_int {
                                        current_block = 7164182851696563206;
                                        break;
                                    }
                                } else {
                                    if xmlPatternAdd(
                                        ctxt,
                                        (*ctxt).comp,
                                        XML_OP_PARENT,
                                        0 as *mut xmlChar,
                                        0 as *mut xmlChar,
                                    ) != 0
                                    {
                                        current_block = 7164182851696563206;
                                        break;
                                    }
                                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                                        (*ctxt).cur;
                                    } else {
                                    };
                                    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                            && *(*ctxt).cur as std::ffi::c_int
                                                <= 0xa as std::ffi::c_int
                                        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                    {
                                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                                            (*ctxt).cur;
                                        } else {
                                        };
                                    }
                                    if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                                        (*ctxt).error = 1 as std::ffi::c_int;
                                        current_block = 7164182851696563206;
                                        break;
                                    } else {
                                        xmlCompileStepPattern(ctxt);
                                        if (*ctxt).error != 0 as std::ffi::c_int {
                                            current_block = 7164182851696563206;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            match current_block {
                7164182851696563206 => {}
                _ => {
                    if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
                        (*ctxt).error = 1 as std::ffi::c_int;
                    }
                }
            }
        }
        _ => {}
    };
}
#[c2rust::src_loc = "1332:1"]
unsafe extern "C" fn xmlCompileIDCXPathPath(mut ctxt: xmlPatParserContextPtr) {
    let mut current_block: u64;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if !(*(*ctxt).cur as std::ffi::c_int == '/' as i32) {
        (*(*ctxt).comp).flags |= (1 as std::ffi::c_int) << 9 as std::ffi::c_int;
        if *(*ctxt).cur as std::ffi::c_int == '.' as i32 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
            if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                if xmlPatternAdd(
                    ctxt,
                    (*ctxt).comp,
                    XML_OP_ELEM,
                    0 as *mut xmlChar,
                    0 as *mut xmlChar,
                ) != 0
                {
                    current_block = 16537658317890346129;
                } else {
                    return;
                }
            } else if *(*ctxt).cur as std::ffi::c_int != '/' as i32 {
                current_block = 16537658317890346129;
            } else {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
                    if *((*ctxt).cur).offset(-(1 as std::ffi::c_int) as isize) as std::ffi::c_int
                        == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int
                            <= *((*ctxt).cur).offset(-(1 as std::ffi::c_int) as isize)
                                as std::ffi::c_int
                            && *((*ctxt).cur).offset(-(1 as std::ffi::c_int) as isize)
                                as std::ffi::c_int
                                <= 0xa as std::ffi::c_int
                        || *((*ctxt).cur).offset(-(1 as std::ffi::c_int) as isize)
                            as std::ffi::c_int
                            == 0xd as std::ffi::c_int
                    {
                        current_block = 16537658317890346129;
                    } else if xmlPatternAdd(
                        ctxt,
                        (*ctxt).comp,
                        XML_OP_ANCESTOR,
                        0 as *mut xmlChar,
                        0 as *mut xmlChar,
                    ) != 0
                    {
                        current_block = 16537658317890346129;
                    } else {
                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                            (*ctxt).cur;
                        } else {
                        };
                        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                        {
                            if *(*ctxt).cur as std::ffi::c_int != 0 {
                                (*ctxt).cur = ((*ctxt).cur).offset(1);
                                (*ctxt).cur;
                            } else {
                            };
                        }
                        current_block = 11042950489265723346;
                    }
                } else {
                    current_block = 11042950489265723346;
                }
                match current_block {
                    16537658317890346129 => {}
                    _ => {
                        if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                            current_block = 7152008043368534288;
                        } else {
                            current_block = 2719512138335094285;
                        }
                    }
                }
            }
        } else {
            current_block = 2719512138335094285;
        }
        match current_block {
            16537658317890346129 => {}
            _ => {
                loop {
                    match current_block {
                        7152008043368534288 => {
                            (*ctxt).error = 1 as std::ffi::c_int;
                            return;
                        }
                        _ => {
                            xmlCompileStepPattern(ctxt);
                            if (*ctxt).error != 0 as std::ffi::c_int {
                                current_block = 16537658317890346129;
                                break;
                            }
                            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                            }
                            if *(*ctxt).cur as std::ffi::c_int != '/' as i32 {
                                current_block = 8180496224585318153;
                                break;
                            }
                            if xmlPatternAdd(
                                ctxt,
                                (*ctxt).comp,
                                XML_OP_PARENT,
                                0 as *mut xmlChar,
                                0 as *mut xmlChar,
                            ) != 0
                            {
                                current_block = 16537658317890346129;
                                break;
                            }
                            if *(*ctxt).cur as std::ffi::c_int != 0 {
                                (*ctxt).cur = ((*ctxt).cur).offset(1);
                                (*ctxt).cur;
                            } else {
                            };
                            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                            }
                            if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
                                current_block = 16537658317890346129;
                                break;
                            }
                            if *(*ctxt).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                                current_block = 7152008043368534288;
                                continue;
                            }
                            if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 2719512138335094285;
                            } else {
                                current_block = 8180496224585318153;
                                break;
                            }
                        }
                    }
                }
                match current_block {
                    16537658317890346129 => {}
                    _ => {
                        if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
                            (*ctxt).error = 1 as std::ffi::c_int;
                        }
                        return;
                    }
                }
            }
        }
    }
    (*ctxt).error = 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1494:1"]
unsafe extern "C" fn xmlNewStreamComp(mut size: std::ffi::c_int) -> xmlStreamCompPtr {
    let mut cur: xmlStreamCompPtr = 0 as *mut xmlStreamComp;
    if size < 4 as std::ffi::c_int {
        size = 4 as std::ffi::c_int;
    }
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlStreamComp>() as size_t
    ) as xmlStreamCompPtr;
    if cur.is_null() {
        return 0 as xmlStreamCompPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlStreamComp>() as size_t,
    );
    (*cur).steps = xmlMalloc.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlStreamStep>() as size_t),
    ) as xmlStreamStepPtr;
    if ((*cur).steps).is_null() {
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        return 0 as xmlStreamCompPtr;
    }
    (*cur).nbStep = 0 as std::ffi::c_int;
    (*cur).maxStep = size;
    return cur;
}
#[c2rust::src_loc = "1526:1"]
unsafe extern "C" fn xmlFreeStreamComp(mut comp: xmlStreamCompPtr) {
    if !comp.is_null() {
        if !((*comp).steps).is_null() {
            xmlFree.expect("non-null function pointer")((*comp).steps as *mut std::ffi::c_void);
        }
        if !((*comp).dict).is_null() {
            xmlDictFree((*comp).dict as xmlDictPtr);
        }
        xmlFree.expect("non-null function pointer")(comp as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "1548:1"]
unsafe extern "C" fn xmlStreamCompAddStep(
    mut comp: xmlStreamCompPtr,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
    mut nodeType: std::ffi::c_int,
    mut flags: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlStreamStepPtr = 0 as *mut xmlStreamStep;
    if (*comp).nbStep >= (*comp).maxStep {
        cur = xmlRealloc.expect("non-null function pointer")(
            (*comp).steps as *mut std::ffi::c_void,
            (((*comp).maxStep * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlStreamStep>() as size_t),
        ) as xmlStreamStepPtr;
        if cur.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*comp).steps = cur;
        (*comp).maxStep *= 2 as std::ffi::c_int;
    }
    let fresh13 = (*comp).nbStep;
    (*comp).nbStep = (*comp).nbStep + 1;
    cur = &mut *((*comp).steps).offset(fresh13 as isize) as *mut xmlStreamStep as xmlStreamStepPtr;
    (*cur).flags = flags;
    (*cur).name = name;
    (*cur).ns = ns;
    (*cur).nodeType = nodeType;
    return (*comp).nbStep - 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1580:1"]
unsafe extern "C" fn xmlStreamCompile(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut stream: xmlStreamCompPtr = 0 as *mut xmlStreamComp;
    let mut i: std::ffi::c_int = 0;
    let mut s: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut root: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut flags: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut prevs: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut step: xmlStepOp = _xmlStepOp {
        op: XML_OP_END,
        value: 0 as *const xmlChar,
        value2: 0 as *const xmlChar,
    };
    if comp.is_null() || ((*comp).steps).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*comp).nbStep == 1 as std::ffi::c_int
        && (*((*comp).steps).offset(0 as std::ffi::c_int as isize)).op as std::ffi::c_uint
            == XML_OP_ELEM as std::ffi::c_int as std::ffi::c_uint
        && ((*((*comp).steps).offset(0 as std::ffi::c_int as isize)).value).is_null()
        && ((*((*comp).steps).offset(0 as std::ffi::c_int as isize)).value2).is_null()
    {
        stream = xmlNewStreamComp(0 as std::ffi::c_int);
        if stream.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*stream).flags |= (1 as std::ffi::c_int) << 14 as std::ffi::c_int;
        (*comp).stream = stream;
        return 0 as std::ffi::c_int;
    }
    stream = xmlNewStreamComp((*comp).nbStep / 2 as std::ffi::c_int + 1 as std::ffi::c_int);
    if stream.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*comp).dict).is_null() {
        (*stream).dict = (*comp).dict as *mut xmlDict;
        xmlDictReference((*stream).dict as xmlDictPtr);
    }
    i = 0 as std::ffi::c_int;
    if (*comp).flags & (1 as std::ffi::c_int) << 8 as std::ffi::c_int != 0 {
        (*stream).flags |= (1 as std::ffi::c_int) << 15 as std::ffi::c_int;
    }
    loop {
        if !(i < (*comp).nbStep) {
            current_block = 10380409671385728102;
            break;
        }
        step = *((*comp).steps).offset(i as isize);
        match step.op as std::ffi::c_uint {
            1 => {
                if i != 0 as std::ffi::c_int {
                    current_block = 6337091829978309889;
                    break;
                }
                root = 1 as std::ffi::c_int;
            }
            7 => {
                s = xmlStreamCompAddStep(
                    stream,
                    0 as *const xmlChar,
                    step.value,
                    XML_ELEMENT_NODE as std::ffi::c_int,
                    flags,
                );
                if s < 0 as std::ffi::c_int {
                    current_block = 6337091829978309889;
                    break;
                }
                prevs = s;
                flags = 0 as std::ffi::c_int;
            }
            4 => {
                flags |= XML_STREAM_STEP_ATTR;
                prevs = -(1 as std::ffi::c_int);
                s = xmlStreamCompAddStep(
                    stream,
                    step.value,
                    step.value2,
                    XML_ATTRIBUTE_NODE as std::ffi::c_int,
                    flags,
                );
                flags = 0 as std::ffi::c_int;
                if s < 0 as std::ffi::c_int {
                    current_block = 6337091829978309889;
                    break;
                }
            }
            2 => {
                if (step.value).is_null() && (step.value2).is_null() {
                    if (*comp).nbStep == i + 1 as std::ffi::c_int
                        && flags & XML_STREAM_STEP_DESC != 0
                    {
                        if (*comp).nbStep == i + 1 as std::ffi::c_int {
                            (*stream).flags |= (1 as std::ffi::c_int) << 14 as std::ffi::c_int;
                        }
                        flags |= XML_STREAM_STEP_NODE;
                        s = xmlStreamCompAddStep(
                            stream,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            XML_STREAM_ANY_NODE,
                            flags,
                        );
                        if s < 0 as std::ffi::c_int {
                            current_block = 6337091829978309889;
                            break;
                        }
                        flags = 0 as std::ffi::c_int;
                        if prevs != -(1 as std::ffi::c_int) {
                            (*((*stream).steps).offset(prevs as isize)).flags |=
                                XML_STREAM_STEP_IN_SET;
                            prevs = -(1 as std::ffi::c_int);
                        }
                    }
                } else {
                    s = xmlStreamCompAddStep(
                        stream,
                        step.value,
                        step.value2,
                        XML_ELEMENT_NODE as std::ffi::c_int,
                        flags,
                    );
                    if s < 0 as std::ffi::c_int {
                        current_block = 6337091829978309889;
                        break;
                    }
                    prevs = s;
                    flags = 0 as std::ffi::c_int;
                }
            }
            3 => {
                s = xmlStreamCompAddStep(
                    stream,
                    step.value,
                    step.value2,
                    XML_ELEMENT_NODE as std::ffi::c_int,
                    flags,
                );
                if s < 0 as std::ffi::c_int {
                    current_block = 6337091829978309889;
                    break;
                }
                prevs = s;
                flags = 0 as std::ffi::c_int;
            }
            8 => {
                s = xmlStreamCompAddStep(
                    stream,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                    XML_ELEMENT_NODE as std::ffi::c_int,
                    flags,
                );
                if s < 0 as std::ffi::c_int {
                    current_block = 6337091829978309889;
                    break;
                }
                prevs = s;
                flags = 0 as std::ffi::c_int;
            }
            6 => {
                if !(flags & XML_STREAM_STEP_DESC != 0) {
                    flags |= XML_STREAM_STEP_DESC;
                    if (*stream).flags & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                        == 0 as std::ffi::c_int
                    {
                        (*stream).flags |= (1 as std::ffi::c_int) << 16 as std::ffi::c_int;
                    }
                }
            }
            0 | 5 | _ => {}
        }
        i += 1;
        i;
    }
    match current_block {
        10380409671385728102 => {
            if root == 0
                && (*comp).flags
                    & (XML_PATTERN_XPATH as std::ffi::c_int
                        | XML_PATTERN_XSSEL as std::ffi::c_int
                        | XML_PATTERN_XSFIELD as std::ffi::c_int)
                    == 0 as std::ffi::c_int
            {
                if (*stream).flags & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                    == 0 as std::ffi::c_int
                {
                    (*stream).flags |= (1 as std::ffi::c_int) << 16 as std::ffi::c_int;
                }
                if (*stream).nbStep > 0 as std::ffi::c_int {
                    if (*((*stream).steps).offset(0 as std::ffi::c_int as isize)).flags
                        & XML_STREAM_STEP_DESC
                        == 0 as std::ffi::c_int
                    {
                        (*((*stream).steps).offset(0 as std::ffi::c_int as isize)).flags |=
                            XML_STREAM_STEP_DESC;
                    }
                }
            }
            if !((*stream).nbStep <= s) {
                (*((*stream).steps).offset(s as isize)).flags |= XML_STREAM_STEP_FINAL;
                if root != 0 {
                    (*((*stream).steps).offset(0 as std::ffi::c_int as isize)).flags |=
                        XML_STREAM_STEP_ROOT;
                }
                (*comp).stream = stream;
                return 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    xmlFreeStreamComp(stream);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1762:1"]
unsafe extern "C" fn xmlNewStreamCtxt(mut stream: xmlStreamCompPtr) -> xmlStreamCtxtPtr {
    let mut cur: xmlStreamCtxtPtr = 0 as *mut xmlStreamCtxt;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlStreamCtxt>() as size_t
    ) as xmlStreamCtxtPtr;
    if cur.is_null() {
        return 0 as xmlStreamCtxtPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlStreamCtxt>() as size_t,
    );
    (*cur).states = xmlMalloc.expect("non-null function pointer")(
        ((4 as std::ffi::c_int * 2 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
    ) as *mut std::ffi::c_int;
    if ((*cur).states).is_null() {
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        return 0 as xmlStreamCtxtPtr;
    }
    (*cur).nbState = 0 as std::ffi::c_int;
    (*cur).maxState = 4 as std::ffi::c_int;
    (*cur).level = 0 as std::ffi::c_int;
    (*cur).comp = stream;
    (*cur).blockLevel = -(1 as std::ffi::c_int);
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "1794:1"]
pub unsafe extern "C" fn xmlFreeStreamCtxt(mut stream: xmlStreamCtxtPtr) {
    let mut next: xmlStreamCtxtPtr = 0 as *mut xmlStreamCtxt;
    while !stream.is_null() {
        next = (*stream).next as xmlStreamCtxtPtr;
        if !((*stream).states).is_null() {
            xmlFree.expect("non-null function pointer")((*stream).states as *mut std::ffi::c_void);
        }
        xmlFree.expect("non-null function pointer")(stream as *mut std::ffi::c_void);
        stream = next;
    }
}
#[c2rust::src_loc = "1816:1"]
unsafe extern "C" fn xmlStreamCtxtAddState(
    mut comp: xmlStreamCtxtPtr,
    mut idx: std::ffi::c_int,
    mut level: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    i = 0 as std::ffi::c_int;
    while i < (*comp).nbState {
        if *((*comp).states).offset((2 as std::ffi::c_int * i) as isize) < 0 as std::ffi::c_int {
            *((*comp).states).offset((2 as std::ffi::c_int * i) as isize) = idx;
            *((*comp).states).offset((2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize) =
                level;
            return i;
        }
        i += 1;
        i;
    }
    if (*comp).nbState >= (*comp).maxState {
        let mut cur: *mut std::ffi::c_int = 0 as *mut std::ffi::c_int;
        cur = xmlRealloc.expect("non-null function pointer")(
            (*comp).states as *mut std::ffi::c_void,
            (((*comp).maxState * 4 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
        ) as *mut std::ffi::c_int;
        if cur.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*comp).states = cur;
        (*comp).maxState *= 2 as std::ffi::c_int;
    }
    *((*comp).states).offset((2 as std::ffi::c_int * (*comp).nbState) as isize) = idx;
    let fresh14 = (*comp).nbState;
    (*comp).nbState = (*comp).nbState + 1;
    *((*comp).states).offset((2 as std::ffi::c_int * fresh14 + 1 as std::ffi::c_int) as isize) =
        level;
    return (*comp).nbState - 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1860:1"]
unsafe extern "C" fn xmlStreamPushInternal(
    mut stream: xmlStreamCtxtPtr,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
    mut nodeType: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut err: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut final_0: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut m: std::ffi::c_int = 0;
    let mut match_0: std::ffi::c_int = 0;
    let mut stepNr: std::ffi::c_int = 0;
    let mut desc: std::ffi::c_int = 0;
    let mut comp: xmlStreamCompPtr = 0 as *mut xmlStreamComp;
    let mut step: xmlStreamStep = _xmlStreamStep {
        flags: 0,
        name: 0 as *const xmlChar,
        ns: 0 as *const xmlChar,
        nodeType: 0,
    };
    if stream.is_null() || (*stream).nbState < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    while !stream.is_null() {
        comp = (*stream).comp;
        if nodeType == XML_ELEMENT_NODE as std::ffi::c_int && name.is_null() && ns.is_null() {
            (*stream).nbState = 0 as std::ffi::c_int;
            (*stream).level = 0 as std::ffi::c_int;
            (*stream).blockLevel = -(1 as std::ffi::c_int);
            if (*comp).flags & (1 as std::ffi::c_int) << 15 as std::ffi::c_int != 0 {
                if (*comp).nbStep == 0 as std::ffi::c_int {
                    ret = 1 as std::ffi::c_int;
                } else if (*comp).nbStep == 1 as std::ffi::c_int
                    && (*((*comp).steps).offset(0 as std::ffi::c_int as isize)).nodeType
                        == XML_STREAM_ANY_NODE
                    && (*((*comp).steps).offset(0 as std::ffi::c_int as isize)).flags
                        & XML_STREAM_STEP_DESC
                        != 0
                {
                    ret = 1 as std::ffi::c_int;
                } else if (*((*comp).steps).offset(0 as std::ffi::c_int as isize)).flags
                    & XML_STREAM_STEP_ROOT
                    != 0
                {
                    tmp = xmlStreamCtxtAddState(stream, 0 as std::ffi::c_int, 0 as std::ffi::c_int);
                    if tmp < 0 as std::ffi::c_int {
                        err += 1;
                        err;
                    }
                }
            }
            stream = (*stream).next as xmlStreamCtxtPtr;
        } else {
            if (*comp).nbStep == 0 as std::ffi::c_int {
                if (*stream).flags & XML_PATTERN_XPATH as std::ffi::c_int != 0 {
                    stream = (*stream).next as xmlStreamCtxtPtr;
                    continue;
                } else {
                    if nodeType != XML_ATTRIBUTE_NODE as std::ffi::c_int
                        && ((*stream).flags
                            & (XML_PATTERN_XPATH as std::ffi::c_int
                                | XML_PATTERN_XSSEL as std::ffi::c_int
                                | XML_PATTERN_XSFIELD as std::ffi::c_int)
                            == 0 as std::ffi::c_int
                            || (*stream).level == 0 as std::ffi::c_int)
                    {
                        ret = 1 as std::ffi::c_int;
                    }
                    (*stream).level += 1;
                    (*stream).level;
                }
            } else if (*stream).blockLevel != -(1 as std::ffi::c_int) {
                (*stream).level += 1;
                (*stream).level;
            } else if nodeType != XML_ELEMENT_NODE as std::ffi::c_int
                && nodeType != XML_ATTRIBUTE_NODE as std::ffi::c_int
                && (*comp).flags & (1 as std::ffi::c_int) << 14 as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                (*stream).level += 1;
                (*stream).level;
            } else {
                i = 0 as std::ffi::c_int;
                m = (*stream).nbState;
                while i < m {
                    if (*comp).flags & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                        == 0 as std::ffi::c_int
                    {
                        stepNr = *((*stream).states).offset(
                            (2 as std::ffi::c_int * ((*stream).nbState - 1 as std::ffi::c_int))
                                as isize,
                        );
                        if *((*stream).states).offset(
                            (2 as std::ffi::c_int * ((*stream).nbState - 1 as std::ffi::c_int)
                                + 1 as std::ffi::c_int) as isize,
                        ) < (*stream).level
                        {
                            return -(1 as std::ffi::c_int);
                        }
                        desc = 0 as std::ffi::c_int;
                        i = m;
                        current_block = 10758786907990354186;
                    } else {
                        stepNr = *((*stream).states).offset((2 as std::ffi::c_int * i) as isize);
                        if stepNr < 0 as std::ffi::c_int {
                            current_block = 2103285777783979771;
                        } else {
                            tmp = *((*stream).states)
                                .offset((2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize);
                            if tmp > (*stream).level {
                                current_block = 2103285777783979771;
                            } else {
                                desc = (*((*comp).steps).offset(stepNr as isize)).flags
                                    & XML_STREAM_STEP_DESC;
                                if tmp < (*stream).level && desc == 0 {
                                    current_block = 2103285777783979771;
                                } else {
                                    current_block = 10758786907990354186;
                                }
                            }
                        }
                    }
                    match current_block {
                        10758786907990354186 => {
                            step = *((*comp).steps).offset(stepNr as isize);
                            if step.nodeType != nodeType {
                                if step.nodeType == XML_ATTRIBUTE_NODE as std::ffi::c_int {
                                    if (*comp).flags
                                        & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                                        == 0 as std::ffi::c_int
                                    {
                                        (*stream).blockLevel =
                                            (*stream).level + 1 as std::ffi::c_int;
                                    }
                                    current_block = 2103285777783979771;
                                } else if step.nodeType != XML_STREAM_ANY_NODE {
                                    current_block = 2103285777783979771;
                                } else {
                                    current_block = 16738040538446813684;
                                }
                            } else {
                                current_block = 16738040538446813684;
                            }
                            match current_block {
                                2103285777783979771 => {}
                                _ => {
                                    match_0 = 0 as std::ffi::c_int;
                                    if step.nodeType == XML_STREAM_ANY_NODE {
                                        match_0 = 1 as std::ffi::c_int;
                                    } else if (step.name).is_null() {
                                        if (step.ns).is_null() {
                                            match_0 = 1 as std::ffi::c_int;
                                        } else if !ns.is_null() {
                                            match_0 = xmlStrEqual(step.ns, ns);
                                        }
                                    } else if (step.ns
                                        != 0 as *mut std::ffi::c_void as *const xmlChar)
                                        as std::ffi::c_int
                                        == (ns != 0 as *mut std::ffi::c_void as *const xmlChar)
                                            as std::ffi::c_int
                                        && !name.is_null()
                                        && *(step.name).offset(0 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == *name.offset(0 as std::ffi::c_int as isize)
                                                as std::ffi::c_int
                                        && xmlStrEqual(step.name, name) != 0
                                        && (step.ns == ns || xmlStrEqual(step.ns, ns) != 0)
                                    {
                                        match_0 = 1 as std::ffi::c_int;
                                    }
                                    if match_0 != 0 {
                                        final_0 = step.flags & XML_STREAM_STEP_FINAL;
                                        if desc != 0 {
                                            if final_0 != 0 {
                                                ret = 1 as std::ffi::c_int;
                                            } else {
                                                xmlStreamCtxtAddState(
                                                    stream,
                                                    stepNr + 1 as std::ffi::c_int,
                                                    (*stream).level + 1 as std::ffi::c_int,
                                                );
                                            }
                                        } else if final_0 != 0 {
                                            ret = 1 as std::ffi::c_int;
                                        } else {
                                            xmlStreamCtxtAddState(
                                                stream,
                                                stepNr + 1 as std::ffi::c_int,
                                                (*stream).level + 1 as std::ffi::c_int,
                                            );
                                        }
                                        if ret != 1 as std::ffi::c_int
                                            && step.flags & XML_STREAM_STEP_IN_SET != 0
                                        {
                                            ret = 1 as std::ffi::c_int;
                                        }
                                    }
                                    if (*comp).flags
                                        & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                                        == 0 as std::ffi::c_int
                                        && (match_0 == 0 || final_0 != 0)
                                    {
                                        (*stream).blockLevel =
                                            (*stream).level + 1 as std::ffi::c_int;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                    i;
                }
                (*stream).level += 1;
                (*stream).level;
                step = *((*comp).steps).offset(0 as std::ffi::c_int as isize);
                if !(step.flags & XML_STREAM_STEP_ROOT != 0) {
                    desc = step.flags & XML_STREAM_STEP_DESC;
                    if (*stream).flags
                        & (XML_PATTERN_XPATH as std::ffi::c_int
                            | XML_PATTERN_XSSEL as std::ffi::c_int
                            | XML_PATTERN_XSFIELD as std::ffi::c_int)
                        != 0
                    {
                        if (*stream).level == 1 as std::ffi::c_int {
                            if (*stream).flags
                                & (XML_PATTERN_XSSEL as std::ffi::c_int
                                    | XML_PATTERN_XSFIELD as std::ffi::c_int)
                                != 0
                            {
                                current_block = 14540141623709441692;
                            } else {
                                current_block = 3582711643692649304;
                            }
                        } else if desc != 0 {
                            current_block = 3582711643692649304;
                        } else if (*stream).level == 2 as std::ffi::c_int
                            && (*stream).flags
                                & (XML_PATTERN_XSSEL as std::ffi::c_int
                                    | XML_PATTERN_XSFIELD as std::ffi::c_int)
                                != 0
                        {
                            current_block = 3582711643692649304;
                        } else {
                            current_block = 14540141623709441692;
                        }
                    } else {
                        current_block = 3582711643692649304;
                    }
                    match current_block {
                        14540141623709441692 => {}
                        _ => {
                            if step.nodeType != nodeType {
                                if nodeType == XML_ATTRIBUTE_NODE as std::ffi::c_int {
                                    current_block = 14540141623709441692;
                                } else if step.nodeType != XML_STREAM_ANY_NODE {
                                    current_block = 14540141623709441692;
                                } else {
                                    current_block = 16313536926714486912;
                                }
                            } else {
                                current_block = 16313536926714486912;
                            }
                            match current_block {
                                14540141623709441692 => {}
                                _ => {
                                    match_0 = 0 as std::ffi::c_int;
                                    if step.nodeType == XML_STREAM_ANY_NODE {
                                        match_0 = 1 as std::ffi::c_int;
                                    } else if (step.name).is_null() {
                                        if (step.ns).is_null() {
                                            match_0 = 1 as std::ffi::c_int;
                                        } else if !ns.is_null() {
                                            match_0 = xmlStrEqual(step.ns, ns);
                                        }
                                    } else if (step.ns
                                        != 0 as *mut std::ffi::c_void as *const xmlChar)
                                        as std::ffi::c_int
                                        == (ns != 0 as *mut std::ffi::c_void as *const xmlChar)
                                            as std::ffi::c_int
                                        && !name.is_null()
                                        && *(step.name).offset(0 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == *name.offset(0 as std::ffi::c_int as isize)
                                                as std::ffi::c_int
                                        && xmlStrEqual(step.name, name) != 0
                                        && (step.ns == ns || xmlStrEqual(step.ns, ns) != 0)
                                    {
                                        match_0 = 1 as std::ffi::c_int;
                                    }
                                    final_0 = step.flags & XML_STREAM_STEP_FINAL;
                                    if match_0 != 0 {
                                        if final_0 != 0 {
                                            ret = 1 as std::ffi::c_int;
                                        } else {
                                            xmlStreamCtxtAddState(
                                                stream,
                                                1 as std::ffi::c_int,
                                                (*stream).level,
                                            );
                                        }
                                        if ret != 1 as std::ffi::c_int
                                            && step.flags & XML_STREAM_STEP_IN_SET != 0
                                        {
                                            ret = 1 as std::ffi::c_int;
                                        }
                                    }
                                    if (*comp).flags
                                        & (1 as std::ffi::c_int) << 16 as std::ffi::c_int
                                        == 0 as std::ffi::c_int
                                        && (match_0 == 0 || final_0 != 0)
                                    {
                                        (*stream).blockLevel = (*stream).level;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            stream = (*stream).next as xmlStreamCtxtPtr;
        }
    }
    if err > 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2219:1"]
pub unsafe extern "C" fn xmlStreamPush(
    mut stream: xmlStreamCtxtPtr,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
) -> std::ffi::c_int {
    return xmlStreamPushInternal(stream, name, ns, XML_ELEMENT_NODE as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2244:1"]
pub unsafe extern "C" fn xmlStreamPushNode(
    mut stream: xmlStreamCtxtPtr,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
    mut nodeType: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlStreamPushInternal(stream, name, ns, nodeType);
}
#[no_mangle]
#[c2rust::src_loc = "2269:1"]
pub unsafe extern "C" fn xmlStreamPushAttr(
    mut stream: xmlStreamCtxtPtr,
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
) -> std::ffi::c_int {
    return xmlStreamPushInternal(stream, name, ns, XML_ATTRIBUTE_NODE as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2283:1"]
pub unsafe extern "C" fn xmlStreamPop(mut stream: xmlStreamCtxtPtr) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut lev: std::ffi::c_int = 0;
    if stream.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !stream.is_null() {
        if (*stream).blockLevel == (*stream).level {
            (*stream).blockLevel = -(1 as std::ffi::c_int);
        }
        if (*stream).level != 0 {
            (*stream).level -= 1;
            (*stream).level;
        }
        i = (*stream).nbState - 1 as std::ffi::c_int;
        while i >= 0 as std::ffi::c_int {
            lev = *((*stream).states)
                .offset((2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as isize);
            if lev > (*stream).level {
                (*stream).nbState -= 1;
                (*stream).nbState;
            }
            if lev <= (*stream).level {
                break;
            }
            i -= 1;
            i;
        }
        stream = (*stream).next as xmlStreamCtxtPtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2331:1"]
pub unsafe extern "C" fn xmlStreamWantsAnyNode(
    mut streamCtxt: xmlStreamCtxtPtr,
) -> std::ffi::c_int {
    if streamCtxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !streamCtxt.is_null() {
        if (*(*streamCtxt).comp).flags & (1 as std::ffi::c_int) << 14 as std::ffi::c_int != 0 {
            return 1 as std::ffi::c_int;
        }
        streamCtxt = (*streamCtxt).next as xmlStreamCtxtPtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2361:1"]
pub unsafe extern "C" fn xmlPatterncompile(
    mut pattern: *const xmlChar,
    mut dict: *mut xmlDict,
    mut flags: std::ffi::c_int,
    mut namespaces: *mut *const xmlChar,
) -> xmlPatternPtr {
    let mut current_block: u64;
    let mut ret: xmlPatternPtr = 0 as xmlPatternPtr;
    let mut cur: xmlPatternPtr = 0 as *mut xmlPattern;
    let mut ctxt: xmlPatParserContextPtr = 0 as xmlPatParserContextPtr;
    let mut or: *const xmlChar = 0 as *const xmlChar;
    let mut start: *const xmlChar = 0 as *const xmlChar;
    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
    let mut type_0: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut streamable: std::ffi::c_int = 1 as std::ffi::c_int;
    if pattern.is_null() {
        return 0 as xmlPatternPtr;
    }
    start = pattern;
    or = start;
    loop {
        if !(*or as std::ffi::c_int != 0 as std::ffi::c_int) {
            current_block = 313581471991351815;
            break;
        }
        tmp = 0 as *mut xmlChar;
        while *or as std::ffi::c_int != 0 as std::ffi::c_int && *or as std::ffi::c_int != '|' as i32
        {
            or = or.offset(1);
            or;
        }
        if *or as std::ffi::c_int == 0 as std::ffi::c_int {
            ctxt = xmlNewPatParserContext(start, dict as xmlDictPtr, namespaces);
        } else {
            tmp = xmlStrndup(
                start,
                or.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
            );
            if !tmp.is_null() {
                ctxt = xmlNewPatParserContext(tmp, dict as xmlDictPtr, namespaces);
            }
            or = or.offset(1);
            or;
        }
        if ctxt.is_null() {
            current_block = 12454632282830956338;
            break;
        }
        cur = xmlNewPattern();
        if cur.is_null() {
            current_block = 12454632282830956338;
            break;
        }
        if !dict.is_null() {
            (*cur).dict = dict as xmlDictPtr;
            xmlDictReference(dict as xmlDictPtr);
        }
        if ret.is_null() {
            ret = cur;
        } else {
            (*cur).next = (*ret).next;
            (*ret).next = cur as *mut _xmlPattern;
        }
        (*cur).flags = flags;
        (*ctxt).comp = cur;
        if (*cur).flags
            & (XML_PATTERN_XSSEL as std::ffi::c_int | XML_PATTERN_XSFIELD as std::ffi::c_int)
            != 0
        {
            xmlCompileIDCXPathPath(ctxt);
        } else {
            xmlCompilePathPattern(ctxt);
        }
        if (*ctxt).error != 0 as std::ffi::c_int {
            current_block = 12454632282830956338;
            break;
        }
        xmlFreePatParserContext(ctxt);
        ctxt = 0 as xmlPatParserContextPtr;
        if streamable != 0 {
            if type_0 == 0 as std::ffi::c_int {
                type_0 = (*cur).flags
                    & ((1 as std::ffi::c_int) << 8 as std::ffi::c_int
                        | (1 as std::ffi::c_int) << 9 as std::ffi::c_int);
            } else if type_0 == (1 as std::ffi::c_int) << 8 as std::ffi::c_int {
                if (*cur).flags & (1 as std::ffi::c_int) << 9 as std::ffi::c_int != 0 {
                    streamable = 0 as std::ffi::c_int;
                }
            } else if type_0 == (1 as std::ffi::c_int) << 9 as std::ffi::c_int {
                if (*cur).flags & (1 as std::ffi::c_int) << 8 as std::ffi::c_int != 0 {
                    streamable = 0 as std::ffi::c_int;
                }
            }
        }
        if streamable != 0 {
            xmlStreamCompile(cur);
        }
        if xmlReversePattern(cur) < 0 as std::ffi::c_int {
            current_block = 12454632282830956338;
            break;
        }
        if !tmp.is_null() {
            xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            tmp = 0 as *mut xmlChar;
        }
        start = or;
    }
    match current_block {
        12454632282830956338 => {
            if !ctxt.is_null() {
                xmlFreePatParserContext(ctxt);
            }
            if !ret.is_null() {
                xmlFreePattern(ret);
            }
            if !tmp.is_null() {
                xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            }
            return 0 as xmlPatternPtr;
        }
        _ => {
            if streamable == 0 as std::ffi::c_int {
                cur = ret;
                while !cur.is_null() {
                    if !((*cur).stream).is_null() {
                        xmlFreeStreamComp((*cur).stream);
                        (*cur).stream = 0 as xmlStreamCompPtr;
                    }
                    cur = (*cur).next as xmlPatternPtr;
                }
            }
            return ret;
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "2466:1"]
pub unsafe extern "C" fn xmlPatternMatch(
    mut comp: xmlPatternPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if comp.is_null() || node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !comp.is_null() {
        ret = xmlPatMatch(comp, node);
        if ret != 0 as std::ffi::c_int {
            return ret;
        }
        comp = (*comp).next as xmlPatternPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2492:1"]
pub unsafe extern "C" fn xmlPatternGetStreamCtxt(mut comp: xmlPatternPtr) -> xmlStreamCtxtPtr {
    let mut current_block: u64;
    let mut ret: xmlStreamCtxtPtr = 0 as xmlStreamCtxtPtr;
    let mut cur: xmlStreamCtxtPtr = 0 as *mut xmlStreamCtxt;
    if comp.is_null() || ((*comp).stream).is_null() {
        return 0 as xmlStreamCtxtPtr;
    }
    loop {
        if comp.is_null() {
            current_block = 11650488183268122163;
            break;
        }
        if ((*comp).stream).is_null() {
            current_block = 17826514756119546710;
            break;
        }
        cur = xmlNewStreamCtxt((*comp).stream);
        if cur.is_null() {
            current_block = 17826514756119546710;
            break;
        }
        if ret.is_null() {
            ret = cur;
        } else {
            (*cur).next = (*ret).next;
            (*ret).next = cur as *mut _xmlStreamCtxt;
        }
        (*cur).flags = (*comp).flags;
        comp = (*comp).next as xmlPatternPtr;
    }
    match current_block {
        11650488183268122163 => return ret,
        _ => {
            xmlFreeStreamCtxt(ret);
            return 0 as xmlStreamCtxtPtr;
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "2530:1"]
pub unsafe extern "C" fn xmlPatternStreamable(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !comp.is_null() {
        if ((*comp).stream).is_null() {
            return 0 as std::ffi::c_int;
        }
        comp = (*comp).next as xmlPatternPtr;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2551:1"]
pub unsafe extern "C" fn xmlPatternMaxDepth(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !comp.is_null() {
        if ((*comp).stream).is_null() {
            return -(1 as std::ffi::c_int);
        }
        i = 0 as std::ffi::c_int;
        while i < (*(*comp).stream).nbStep {
            if (*((*(*comp).stream).steps).offset(i as isize)).flags & XML_STREAM_STEP_DESC != 0 {
                return -(2 as std::ffi::c_int);
            }
            i += 1;
            i;
        }
        if (*(*comp).stream).nbStep > ret {
            ret = (*(*comp).stream).nbStep;
        }
        comp = (*comp).next as xmlPatternPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2579:1"]
pub unsafe extern "C" fn xmlPatternMinDepth(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 12345678 as std::ffi::c_int;
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !comp.is_null() {
        if ((*comp).stream).is_null() {
            return -(1 as std::ffi::c_int);
        }
        if (*(*comp).stream).nbStep < ret {
            ret = (*(*comp).stream).nbStep;
        }
        if ret == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        comp = (*comp).next as xmlPatternPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2604:1"]
pub unsafe extern "C" fn xmlPatternFromRoot(mut comp: xmlPatternPtr) -> std::ffi::c_int {
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while !comp.is_null() {
        if ((*comp).stream).is_null() {
            return -(1 as std::ffi::c_int);
        }
        if (*comp).flags & (1 as std::ffi::c_int) << 8 as std::ffi::c_int != 0 {
            return 1 as std::ffi::c_int;
        }
        comp = (*comp).next as xmlPatternPtr;
    }
    return 0 as std::ffi::c_int;
}
