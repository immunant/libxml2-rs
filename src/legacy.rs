use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:11"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:16"]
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXHandler, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:16"]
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
#[c2rust::header_src = "/usr/include/iconv.h:16"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:16"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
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
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "883:11"]
        pub fn xmlParserValidityError(
            ctx: *mut std::ffi::c_void,
            msg: *const std::ffi::c_char,
            ...
        );
        #[c2rust::src_loc = "887:11"]
        pub fn xmlParserValidityWarning(
            ctx: *mut std::ffi::c_void,
            msg: *const std::ffi::c_char,
            ...
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:19"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "28:1"]
    pub type htmlParserCtxtPtr = xmlParserCtxtPtr;
    use super::tree_h::xmlParserCtxtPtr;
}
#[c2rust::header_src = "/usr/include/string.h:14"]
pub mod string_h {
    extern "C" {
        #[c2rust::src_loc = "156:1"]
        pub fn strcmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:16"]
pub mod SAX2_h {
    use super::tree_h::{
        xmlElementContent, xmlElementContentPtr, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr,
        xmlParserInputPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:11"]
        pub fn xmlSAX2GetPublicId(ctx: *mut std::ffi::c_void) -> *const xmlChar;
        #[c2rust::src_loc = "26:11"]
        pub fn xmlSAX2GetSystemId(ctx: *mut std::ffi::c_void) -> *const xmlChar;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:16"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
    extern "C" {
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictPtr};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{__xmlGenericError, __xmlGenericErrorContext};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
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
use self::string_h::strcmp;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufPtr, xmlDoc, xmlDocPtr, xmlElementContent,
    xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsPtr,
    xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer,
    xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocator,
    xmlSAXLocatorPtr, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF,
    XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE,
    XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
    XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE,
    XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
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
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlParserValidityError,
    xmlParserValidityWarning, xmlStructuredErrorFunc, XML_ERR_ERROR, XML_ERR_FATAL, XML_ERR_NONE,
    XML_ERR_WARNING,
};
pub use self::xmlstring_h::xmlChar;
pub use self::HTMLparser_h::htmlParserCtxtPtr;
use self::SAX2_h::{
    xmlSAX2AttributeDecl, xmlSAX2CDataBlock, xmlSAX2Characters, xmlSAX2Comment, xmlSAX2ElementDecl,
    xmlSAX2EndDocument, xmlSAX2EndElement, xmlSAX2EntityDecl, xmlSAX2ExternalSubset,
    xmlSAX2GetColumnNumber, xmlSAX2GetEntity, xmlSAX2GetLineNumber, xmlSAX2GetParameterEntity,
    xmlSAX2GetPublicId, xmlSAX2GetSystemId, xmlSAX2HasExternalSubset, xmlSAX2HasInternalSubset,
    xmlSAX2InternalSubset, xmlSAX2IsStandalone, xmlSAX2NotationDecl, xmlSAX2ProcessingInstruction,
    xmlSAX2Reference, xmlSAX2ResolveEntity, xmlSAX2StartDocument, xmlSAX2StartElement,
    xmlSAX2UnparsedEntityDecl,
};
#[no_mangle]
#[c2rust::src_loc = "49:1"]
pub unsafe extern "C" fn htmlDecodeEntities(
    mut ctxt: htmlParserCtxtPtr,
    mut len: std::ffi::c_int,
    mut end: xmlChar,
    mut end2: xmlChar,
    mut end3: xmlChar,
) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"htmlDecodeEntities() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "72:1"]
pub unsafe extern "C" fn xmlInitializePredefinedEntities() {}
#[no_mangle]
#[c2rust::src_loc = "83:1"]
pub unsafe extern "C" fn xmlCleanupPredefinedEntities() {}
#[c2rust::src_loc = "88:20"]
static mut xmlFeaturesList: [*const std::ffi::c_char; 42] = [
    b"validate\0" as *const u8 as *const std::ffi::c_char,
    b"load subset\0" as *const u8 as *const std::ffi::c_char,
    b"keep blanks\0" as *const u8 as *const std::ffi::c_char,
    b"disable SAX\0" as *const u8 as *const std::ffi::c_char,
    b"fetch external entities\0" as *const u8 as *const std::ffi::c_char,
    b"substitute entities\0" as *const u8 as *const std::ffi::c_char,
    b"gather line info\0" as *const u8 as *const std::ffi::c_char,
    b"user data\0" as *const u8 as *const std::ffi::c_char,
    b"is html\0" as *const u8 as *const std::ffi::c_char,
    b"is standalone\0" as *const u8 as *const std::ffi::c_char,
    b"stop parser\0" as *const u8 as *const std::ffi::c_char,
    b"document\0" as *const u8 as *const std::ffi::c_char,
    b"is well formed\0" as *const u8 as *const std::ffi::c_char,
    b"is valid\0" as *const u8 as *const std::ffi::c_char,
    b"SAX block\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function internalSubset\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function isStandalone\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function hasInternalSubset\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function hasExternalSubset\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function resolveEntity\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function getEntity\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function entityDecl\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function notationDecl\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function attributeDecl\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function elementDecl\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function unparsedEntityDecl\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function setDocumentLocator\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function startDocument\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function endDocument\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function startElement\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function endElement\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function reference\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function characters\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function ignorableWhitespace\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function processingInstruction\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function comment\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function warning\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function error\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function fatalError\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function getParameterEntity\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function cdataBlock\0" as *const u8 as *const std::ffi::c_char,
    b"SAX function externalSubset\0" as *const u8 as *const std::ffi::c_char,
];
#[no_mangle]
#[c2rust::src_loc = "144:1"]
pub unsafe extern "C" fn xmlGetFeaturesList(
    mut len: *mut std::ffi::c_int,
    mut result: *mut *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    ret = (::core::mem::size_of::<[*const std::ffi::c_char; 42]>() as std::ffi::c_ulong)
        .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as std::ffi::c_ulong)
        as std::ffi::c_int;
    if len.is_null() || result.is_null() {
        return ret;
    }
    if *len < 0 as std::ffi::c_int || *len >= 1000 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if *len > ret {
        *len = ret;
    }
    i = 0 as std::ffi::c_int;
    while i < *len {
        let ref mut fresh0 = *result.offset(i as isize);
        *fresh0 = xmlFeaturesList[i as usize];
        i += 1;
        i;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "171:1"]
pub unsafe extern "C" fn xmlGetFeature(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const std::ffi::c_char,
    mut result: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    if ctxt.is_null() || name.is_null() || result.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if strcmp(name, b"validate\0" as *const u8 as *const std::ffi::c_char) == 0 {
        *(result as *mut std::ffi::c_int) = (*ctxt).validate;
    } else if strcmp(
        name,
        b"keep blanks\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).keepBlanks;
    } else if strcmp(
        name,
        b"disable SAX\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).disableSAX;
    } else if strcmp(
        name,
        b"fetch external entities\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).loadsubset;
    } else if strcmp(
        name,
        b"substitute entities\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).replaceEntities;
    } else if strcmp(
        name,
        b"gather line info\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).record_info;
    } else if strcmp(name, b"user data\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let ref mut fresh1 = *(result as *mut *mut std::ffi::c_void);
        *fresh1 = (*ctxt).userData;
    } else if strcmp(name, b"is html\0" as *const u8 as *const std::ffi::c_char) == 0 {
        *(result as *mut std::ffi::c_int) = (*ctxt).html;
    } else if strcmp(
        name,
        b"is standalone\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).standalone;
    } else if strcmp(name, b"document\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let ref mut fresh2 = *(result as *mut xmlDocPtr);
        *fresh2 = (*ctxt).myDoc;
    } else if strcmp(
        name,
        b"is well formed\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *(result as *mut std::ffi::c_int) = (*ctxt).wellFormed;
    } else if strcmp(name, b"is valid\0" as *const u8 as *const std::ffi::c_char) == 0 {
        *(result as *mut std::ffi::c_int) = (*ctxt).valid;
    } else if strcmp(name, b"SAX block\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let ref mut fresh3 = *(result as *mut xmlSAXHandlerPtr);
        *fresh3 = (*ctxt).sax as xmlSAXHandlerPtr;
    } else if strcmp(
        name,
        b"SAX function internalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh4 = *(result as *mut internalSubsetSAXFunc);
        *fresh4 = (*(*ctxt).sax).internalSubset;
    } else if strcmp(
        name,
        b"SAX function isStandalone\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh5 = *(result as *mut isStandaloneSAXFunc);
        *fresh5 = (*(*ctxt).sax).isStandalone;
    } else if strcmp(
        name,
        b"SAX function hasInternalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh6 = *(result as *mut hasInternalSubsetSAXFunc);
        *fresh6 = (*(*ctxt).sax).hasInternalSubset;
    } else if strcmp(
        name,
        b"SAX function hasExternalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh7 = *(result as *mut hasExternalSubsetSAXFunc);
        *fresh7 = (*(*ctxt).sax).hasExternalSubset;
    } else if strcmp(
        name,
        b"SAX function resolveEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh8 = *(result as *mut resolveEntitySAXFunc);
        *fresh8 = (*(*ctxt).sax).resolveEntity;
    } else if strcmp(
        name,
        b"SAX function getEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh9 = *(result as *mut getEntitySAXFunc);
        *fresh9 = (*(*ctxt).sax).getEntity;
    } else if strcmp(
        name,
        b"SAX function entityDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh10 = *(result as *mut entityDeclSAXFunc);
        *fresh10 = (*(*ctxt).sax).entityDecl;
    } else if strcmp(
        name,
        b"SAX function notationDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh11 = *(result as *mut notationDeclSAXFunc);
        *fresh11 = (*(*ctxt).sax).notationDecl;
    } else if strcmp(
        name,
        b"SAX function attributeDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh12 = *(result as *mut attributeDeclSAXFunc);
        *fresh12 = (*(*ctxt).sax).attributeDecl;
    } else if strcmp(
        name,
        b"SAX function elementDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh13 = *(result as *mut elementDeclSAXFunc);
        *fresh13 = (*(*ctxt).sax).elementDecl;
    } else if strcmp(
        name,
        b"SAX function unparsedEntityDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh14 = *(result as *mut unparsedEntityDeclSAXFunc);
        *fresh14 = (*(*ctxt).sax).unparsedEntityDecl;
    } else if strcmp(
        name,
        b"SAX function setDocumentLocator\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh15 = *(result as *mut setDocumentLocatorSAXFunc);
        *fresh15 = (*(*ctxt).sax).setDocumentLocator;
    } else if strcmp(
        name,
        b"SAX function startDocument\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh16 = *(result as *mut startDocumentSAXFunc);
        *fresh16 = (*(*ctxt).sax).startDocument;
    } else if strcmp(
        name,
        b"SAX function endDocument\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh17 = *(result as *mut endDocumentSAXFunc);
        *fresh17 = (*(*ctxt).sax).endDocument;
    } else if strcmp(
        name,
        b"SAX function startElement\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh18 = *(result as *mut startElementSAXFunc);
        *fresh18 = (*(*ctxt).sax).startElement;
    } else if strcmp(
        name,
        b"SAX function endElement\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh19 = *(result as *mut endElementSAXFunc);
        *fresh19 = (*(*ctxt).sax).endElement;
    } else if strcmp(
        name,
        b"SAX function reference\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh20 = *(result as *mut referenceSAXFunc);
        *fresh20 = (*(*ctxt).sax).reference;
    } else if strcmp(
        name,
        b"SAX function characters\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh21 = *(result as *mut charactersSAXFunc);
        *fresh21 = (*(*ctxt).sax).characters;
    } else if strcmp(
        name,
        b"SAX function ignorableWhitespace\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh22 = *(result as *mut ignorableWhitespaceSAXFunc);
        *fresh22 = (*(*ctxt).sax).ignorableWhitespace;
    } else if strcmp(
        name,
        b"SAX function processingInstruction\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh23 = *(result as *mut processingInstructionSAXFunc);
        *fresh23 = (*(*ctxt).sax).processingInstruction;
    } else if strcmp(
        name,
        b"SAX function comment\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh24 = *(result as *mut commentSAXFunc);
        *fresh24 = (*(*ctxt).sax).comment;
    } else if strcmp(
        name,
        b"SAX function warning\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh25 = *(result as *mut warningSAXFunc);
        *fresh25 = (*(*ctxt).sax).warning;
    } else if strcmp(
        name,
        b"SAX function error\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh26 = *(result as *mut errorSAXFunc);
        *fresh26 = (*(*ctxt).sax).error;
    } else if strcmp(
        name,
        b"SAX function fatalError\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh27 = *(result as *mut fatalErrorSAXFunc);
        *fresh27 = (*(*ctxt).sax).fatalError;
    } else if strcmp(
        name,
        b"SAX function getParameterEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh28 = *(result as *mut getParameterEntitySAXFunc);
        *fresh28 = (*(*ctxt).sax).getParameterEntity;
    } else if strcmp(
        name,
        b"SAX function cdataBlock\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh29 = *(result as *mut cdataBlockSAXFunc);
        *fresh29 = (*(*ctxt).sax).cdataBlock;
    } else if strcmp(
        name,
        b"SAX function externalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let ref mut fresh30 = *(result as *mut externalSubsetSAXFunc);
        *fresh30 = (*(*ctxt).sax).externalSubset;
    } else {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "280:1"]
pub unsafe extern "C" fn xmlSetFeature(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const std::ffi::c_char,
    mut value: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    if ctxt.is_null() || name.is_null() || value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if strcmp(name, b"validate\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let mut newvalidate: std::ffi::c_int = *(value as *mut std::ffi::c_int);
        if (*ctxt).validate == 0 && newvalidate != 0 as std::ffi::c_int {
            if ((*ctxt).vctxt.warning).is_none() {
                (*ctxt).vctxt.warning = Some(
                    xmlParserValidityWarning
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ) as xmlValidityWarningFunc;
            }
            if ((*ctxt).vctxt.error).is_none() {
                (*ctxt).vctxt.error = Some(
                    xmlParserValidityError
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ) as xmlValidityErrorFunc;
            }
            (*ctxt).vctxt.nodeMax = 0 as std::ffi::c_int;
        }
        (*ctxt).validate = newvalidate;
    } else if strcmp(
        name,
        b"keep blanks\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).keepBlanks = *(value as *mut std::ffi::c_int);
    } else if strcmp(
        name,
        b"disable SAX\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).disableSAX = *(value as *mut std::ffi::c_int);
    } else if strcmp(
        name,
        b"fetch external entities\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).loadsubset = *(value as *mut std::ffi::c_int);
    } else if strcmp(
        name,
        b"substitute entities\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).replaceEntities = *(value as *mut std::ffi::c_int);
    } else if strcmp(
        name,
        b"gather line info\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).record_info = *(value as *mut std::ffi::c_int);
    } else if strcmp(name, b"user data\0" as *const u8 as *const std::ffi::c_char) == 0 {
        (*ctxt).userData = *(value as *mut *mut std::ffi::c_void);
    } else if strcmp(name, b"is html\0" as *const u8 as *const std::ffi::c_char) == 0 {
        (*ctxt).html = *(value as *mut std::ffi::c_int);
    } else if strcmp(
        name,
        b"is standalone\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).standalone = *(value as *mut std::ffi::c_int);
    } else if strcmp(name, b"document\0" as *const u8 as *const std::ffi::c_char) == 0 {
        (*ctxt).myDoc = *(value as *mut xmlDocPtr);
    } else if strcmp(
        name,
        b"is well formed\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*ctxt).wellFormed = *(value as *mut std::ffi::c_int);
    } else if strcmp(name, b"is valid\0" as *const u8 as *const std::ffi::c_char) == 0 {
        (*ctxt).valid = *(value as *mut std::ffi::c_int);
    } else if strcmp(name, b"SAX block\0" as *const u8 as *const std::ffi::c_char) == 0 {
        (*ctxt).sax = *(value as *mut xmlSAXHandlerPtr) as *mut _xmlSAXHandler;
    } else if strcmp(
        name,
        b"SAX function internalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).internalSubset = *(value as *mut internalSubsetSAXFunc);
    } else if strcmp(
        name,
        b"SAX function isStandalone\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).isStandalone = *(value as *mut isStandaloneSAXFunc);
    } else if strcmp(
        name,
        b"SAX function hasInternalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).hasInternalSubset = *(value as *mut hasInternalSubsetSAXFunc);
    } else if strcmp(
        name,
        b"SAX function hasExternalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).hasExternalSubset = *(value as *mut hasExternalSubsetSAXFunc);
    } else if strcmp(
        name,
        b"SAX function resolveEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).resolveEntity = *(value as *mut resolveEntitySAXFunc);
    } else if strcmp(
        name,
        b"SAX function getEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).getEntity = *(value as *mut getEntitySAXFunc);
    } else if strcmp(
        name,
        b"SAX function entityDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).entityDecl = *(value as *mut entityDeclSAXFunc);
    } else if strcmp(
        name,
        b"SAX function notationDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).notationDecl = *(value as *mut notationDeclSAXFunc);
    } else if strcmp(
        name,
        b"SAX function attributeDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).attributeDecl = *(value as *mut attributeDeclSAXFunc);
    } else if strcmp(
        name,
        b"SAX function elementDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).elementDecl = *(value as *mut elementDeclSAXFunc);
    } else if strcmp(
        name,
        b"SAX function unparsedEntityDecl\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).unparsedEntityDecl = *(value as *mut unparsedEntityDeclSAXFunc);
    } else if strcmp(
        name,
        b"SAX function setDocumentLocator\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).setDocumentLocator = *(value as *mut setDocumentLocatorSAXFunc);
    } else if strcmp(
        name,
        b"SAX function startDocument\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).startDocument = *(value as *mut startDocumentSAXFunc);
    } else if strcmp(
        name,
        b"SAX function endDocument\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).endDocument = *(value as *mut endDocumentSAXFunc);
    } else if strcmp(
        name,
        b"SAX function startElement\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).startElement = *(value as *mut startElementSAXFunc);
    } else if strcmp(
        name,
        b"SAX function endElement\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).endElement = *(value as *mut endElementSAXFunc);
    } else if strcmp(
        name,
        b"SAX function reference\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).reference = *(value as *mut referenceSAXFunc);
    } else if strcmp(
        name,
        b"SAX function characters\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).characters = *(value as *mut charactersSAXFunc);
    } else if strcmp(
        name,
        b"SAX function ignorableWhitespace\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).ignorableWhitespace = *(value as *mut ignorableWhitespaceSAXFunc);
    } else if strcmp(
        name,
        b"SAX function processingInstruction\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).processingInstruction = *(value as *mut processingInstructionSAXFunc);
    } else if strcmp(
        name,
        b"SAX function comment\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).comment = *(value as *mut commentSAXFunc);
    } else if strcmp(
        name,
        b"SAX function warning\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).warning = *(value as *mut warningSAXFunc);
    } else if strcmp(
        name,
        b"SAX function error\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).error = *(value as *mut errorSAXFunc);
    } else if strcmp(
        name,
        b"SAX function fatalError\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).fatalError = *(value as *mut fatalErrorSAXFunc);
    } else if strcmp(
        name,
        b"SAX function getParameterEntity\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).getParameterEntity = *(value as *mut getParameterEntitySAXFunc);
    } else if strcmp(
        name,
        b"SAX function cdataBlock\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).cdataBlock = *(value as *mut cdataBlockSAXFunc);
    } else if strcmp(
        name,
        b"SAX function externalSubset\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        (*(*ctxt).sax).externalSubset = *(value as *mut externalSubsetSAXFunc);
    } else {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "409:1"]
pub unsafe extern "C" fn xmlDecodeEntities(
    mut ctxt: xmlParserCtxtPtr,
    mut len: std::ffi::c_int,
    mut what: std::ffi::c_int,
    mut end: xmlChar,
    mut end2: xmlChar,
    mut end3: xmlChar,
) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlDecodeEntities() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "443:1"]
pub unsafe extern "C" fn xmlNamespaceParseNCName(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNamespaceParseNCName() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "476:1"]
pub unsafe extern "C" fn xmlNamespaceParseQName(
    mut ctxt: xmlParserCtxtPtr,
    mut prefix: *mut *mut xmlChar,
) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNamespaceParseQName() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "507:1"]
pub unsafe extern "C" fn xmlNamespaceParseNSDef(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNamespaceParseNSDef() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "530:1"]
pub unsafe extern "C" fn xmlParseQuotedString(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlParseQuotedString() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "558:1"]
pub unsafe extern "C" fn xmlParseNamespace(mut ctxt: xmlParserCtxtPtr) {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlParseNamespace() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "590:1"]
pub unsafe extern "C" fn xmlScanName(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlScanName() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "630:1"]
pub unsafe extern "C" fn xmlParserHandleReference(mut ctxt: xmlParserCtxtPtr) {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlParserHandleReference() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "655:1"]
pub unsafe extern "C" fn xmlHandleEntity(mut ctxt: xmlParserCtxtPtr, mut entity: xmlEntityPtr) {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlHandleEntity() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "678:1"]
pub unsafe extern "C" fn xmlNewGlobalNs(
    mut doc: xmlDocPtr,
    mut href: *const xmlChar,
    mut prefix: *const xmlChar,
) -> xmlNsPtr {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewGlobalNs() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
    return 0 as xmlNsPtr;
}
#[no_mangle]
#[c2rust::src_loc = "700:1"]
pub unsafe extern "C" fn xmlUpgradeOldNs(mut doc: xmlDocPtr) {
    static mut deprecated: std::ffi::c_int = 0 as std::ffi::c_int;
    if deprecated == 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlUpgradeOldNs() deprecated function reached\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        deprecated = 1 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "725:1"]
pub unsafe extern "C" fn xmlEncodeEntities(
    mut doc: xmlDocPtr,
    mut input: *const xmlChar,
) -> *const xmlChar {
    static mut warning: std::ffi::c_int = 1 as std::ffi::c_int;
    if warning != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Deprecated API xmlEncodeEntities() used\n\0" as *const u8 as *const std::ffi::c_char,
        );
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"   change code to use xmlEncodeEntitiesReentrant()\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        warning = 0 as std::ffi::c_int;
    }
    return 0 as *const xmlChar;
}
#[c2rust::src_loc = "746:12"]
static mut deprecated_v1_msg: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "763:1"]
pub unsafe extern "C" fn getPublicId(mut ctx: *mut std::ffi::c_void) -> *const xmlChar {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getPublicId\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetPublicId(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "780:1"]
pub unsafe extern "C" fn getSystemId(mut ctx: *mut std::ffi::c_void) -> *const xmlChar {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getSystemId\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetSystemId(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "796:1"]
pub unsafe extern "C" fn getLineNumber(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getLineNumber\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetLineNumber(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "812:1"]
pub unsafe extern "C" fn getColumnNumber(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getColumnNumber\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetColumnNumber(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "828:1"]
pub unsafe extern "C" fn isStandalone(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"isStandalone\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2IsStandalone(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "844:1"]
pub unsafe extern "C" fn hasInternalSubset(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"hasInternalSubset\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2HasInternalSubset(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "860:1"]
pub unsafe extern "C" fn hasExternalSubset(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"hasExternalSubset\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2HasExternalSubset(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "877:1"]
pub unsafe extern "C" fn internalSubset(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"internalSubset\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2InternalSubset(ctx, name, ExternalID, SystemID);
}
#[no_mangle]
#[c2rust::src_loc = "895:1"]
pub unsafe extern "C" fn externalSubset(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"externalSubset\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2ExternalSubset(ctx, name, ExternalID, SystemID);
}
#[no_mangle]
#[c2rust::src_loc = "918:1"]
pub unsafe extern "C" fn resolveEntity(
    mut ctx: *mut std::ffi::c_void,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) -> xmlParserInputPtr {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"resolveEntity\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2ResolveEntity(ctx, publicId, systemId);
}
#[no_mangle]
#[c2rust::src_loc = "936:1"]
pub unsafe extern "C" fn getEntity(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getEntity\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetEntity(ctx, name);
}
#[no_mangle]
#[c2rust::src_loc = "953:1"]
pub unsafe extern "C" fn getParameterEntity(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getParameterEntity\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return xmlSAX2GetParameterEntity(ctx, name);
}
#[no_mangle]
#[c2rust::src_loc = "973:1"]
pub unsafe extern "C" fn entityDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut content: *mut xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"entityDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2EntityDecl(ctx, name, type_0, publicId, systemId, content);
}
#[no_mangle]
#[c2rust::src_loc = "995:1"]
pub unsafe extern "C" fn attributeDecl(
    mut ctx: *mut std::ffi::c_void,
    mut elem: *const xmlChar,
    mut fullname: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut def: std::ffi::c_int,
    mut defaultValue: *const xmlChar,
    mut tree: xmlEnumerationPtr,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"attributeDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2AttributeDecl(ctx, elem, fullname, type_0, def, defaultValue, tree);
}
#[no_mangle]
#[c2rust::src_loc = "1015:1"]
pub unsafe extern "C" fn elementDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut content: xmlElementContentPtr,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"elementDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2ElementDecl(ctx, name, type_0, content);
}
#[no_mangle]
#[c2rust::src_loc = "1033:1"]
pub unsafe extern "C" fn notationDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"notationDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2NotationDecl(ctx, name, publicId, systemId);
}
#[no_mangle]
#[c2rust::src_loc = "1052:1"]
pub unsafe extern "C" fn unparsedEntityDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut notationName: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"unparsedEntityDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2UnparsedEntityDecl(ctx, name, publicId, systemId, notationName);
}
#[no_mangle]
#[c2rust::src_loc = "1071:1"]
pub unsafe extern "C" fn setDocumentLocator(
    mut ctx: *mut std::ffi::c_void,
    mut loc: xmlSAXLocatorPtr,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"setDocumentLocator\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1085:1"]
pub unsafe extern "C" fn startDocument(mut ctx: *mut std::ffi::c_void) {
    xmlSAX2StartDocument(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "1100:1"]
pub unsafe extern "C" fn endDocument(mut ctx: *mut std::ffi::c_void) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"endDocument\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2EndDocument(ctx);
}
#[no_mangle]
#[c2rust::src_loc = "1119:1"]
pub unsafe extern "C" fn attribute(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut value: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"attribute\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1136:1"]
pub unsafe extern "C" fn startElement(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    xmlSAX2StartElement(ctx, fullname, atts);
}
#[no_mangle]
#[c2rust::src_loc = "1150:1"]
pub unsafe extern "C" fn endElement(mut ctx: *mut std::ffi::c_void, mut name: *const xmlChar) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"endElement\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2EndElement(ctx, name);
}
#[no_mangle]
#[c2rust::src_loc = "1165:1"]
pub unsafe extern "C" fn reference(mut ctx: *mut std::ffi::c_void, mut name: *const xmlChar) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"reference\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2Reference(ctx, name);
}
#[no_mangle]
#[c2rust::src_loc = "1181:1"]
pub unsafe extern "C" fn characters(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"characters\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2Characters(ctx, ch, len);
}
#[no_mangle]
#[c2rust::src_loc = "1198:1"]
pub unsafe extern "C" fn ignorableWhitespace(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"ignorableWhitespace\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1215:1"]
pub unsafe extern "C" fn processingInstruction(
    mut ctx: *mut std::ffi::c_void,
    mut target: *const xmlChar,
    mut data: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"processingInstruction\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2ProcessingInstruction(ctx, target, data);
}
#[no_mangle]
#[c2rust::src_loc = "1232:1"]
pub unsafe extern "C" fn globalNamespace(
    mut ctx: *mut std::ffi::c_void,
    mut href: *const xmlChar,
    mut prefix: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"globalNamespace\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1249:1"]
pub unsafe extern "C" fn setNamespace(mut ctx: *mut std::ffi::c_void, mut name: *const xmlChar) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"setNamespace\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1266:1"]
pub unsafe extern "C" fn getNamespace(mut ctx: *mut std::ffi::c_void) -> xmlNsPtr {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"getNamespace\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return 0 as xmlNsPtr;
}
#[no_mangle]
#[c2rust::src_loc = "1285:1"]
pub unsafe extern "C" fn checkNamespace(
    mut ctx: *mut std::ffi::c_void,
    mut namespace: *mut xmlChar,
) -> std::ffi::c_int {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"checkNamespace\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1302:1"]
pub unsafe extern "C" fn namespaceDecl(
    mut ctx: *mut std::ffi::c_void,
    mut href: *const xmlChar,
    mut prefix: *const xmlChar,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"namespaceDecl\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
}
#[no_mangle]
#[c2rust::src_loc = "1318:1"]
pub unsafe extern "C" fn comment(mut ctx: *mut std::ffi::c_void, mut value: *const xmlChar) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"comment\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2Comment(ctx, value);
}
#[no_mangle]
#[c2rust::src_loc = "1334:1"]
pub unsafe extern "C" fn cdataBlock(
    mut ctx: *mut std::ffi::c_void,
    mut value: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if deprecated_v1_msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated SAXv1 function %s\n\0" as *const u8 as *const std::ffi::c_char,
            b"cdataBlock\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    deprecated_v1_msg += 1;
    deprecated_v1_msg;
    xmlSAX2CDataBlock(ctx, value, len);
}
