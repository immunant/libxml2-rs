use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:10"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlStrcasestr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "63:11"]
        pub fn xmlStrcmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlStrcasecmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlStrncasecmp(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:10"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:10"]
pub mod types_h {
    #[c2rust::src_loc = "41:1"]
    pub type __int32_t = i32;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:36"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "28:1"]
    pub type htmlParserCtxtPtr = xmlParserCtxtPtr;
    #[c2rust::src_loc = "186:5"]
    pub const HTML_PARSE_NOIMPLIED: C2RustUnnamed_2 = 8192;
    #[c2rust::src_loc = "75:1"]
    pub type htmlEntityDesc = _htmlEntityDesc;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "77:8"]
    pub struct _htmlEntityDesc {
        pub value: std::ffi::c_uint,
        pub name: *const std::ffi::c_char,
        pub desc: *const std::ffi::c_char,
    }
    #[c2rust::src_loc = "76:1"]
    pub type htmlEntityDescPtr = *mut htmlEntityDesc;
    #[c2rust::src_loc = "29:1"]
    pub type htmlParserNodeInfo = xmlParserNodeInfo;
    #[c2rust::src_loc = "41:1"]
    pub type htmlElemDesc = _htmlElemDesc;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "43:8"]
    pub struct _htmlElemDesc {
        pub name: *const std::ffi::c_char,
        pub startTag: std::ffi::c_char,
        pub endTag: std::ffi::c_char,
        pub saveEndTag: std::ffi::c_char,
        pub empty: std::ffi::c_char,
        pub depr: std::ffi::c_char,
        pub dtd: std::ffi::c_char,
        pub isinline: std::ffi::c_char,
        pub desc: *const std::ffi::c_char,
        pub subelts: *mut *const std::ffi::c_char,
        pub defaultsubelt: *const std::ffi::c_char,
        pub attrs_opt: *mut *const std::ffi::c_char,
        pub attrs_depr: *mut *const std::ffi::c_char,
        pub attrs_req: *mut *const std::ffi::c_char,
    }
    #[c2rust::src_loc = "42:1"]
    pub type htmlElemDescPtr = *mut htmlElemDesc;
    #[c2rust::src_loc = "188:5"]
    pub const HTML_PARSE_IGNORE_ENC: C2RustUnnamed_2 = 2097152;
    #[c2rust::src_loc = "27:1"]
    pub type htmlParserCtxt = xmlParserCtxt;
    #[c2rust::src_loc = "30:1"]
    pub type htmlSAXHandler = xmlSAXHandler;
    #[c2rust::src_loc = "31:1"]
    pub type htmlSAXHandlerPtr = xmlSAXHandlerPtr;
    #[c2rust::src_loc = "32:1"]
    pub type htmlParserInput = xmlParserInput;
    #[c2rust::src_loc = "33:1"]
    pub type htmlParserInputPtr = xmlParserInputPtr;
    #[c2rust::src_loc = "34:1"]
    pub type htmlDocPtr = xmlDocPtr;
    #[c2rust::src_loc = "35:1"]
    pub type htmlNodePtr = xmlNodePtr;
    #[c2rust::src_loc = "180:5"]
    pub const HTML_PARSE_NODEFDTD: C2RustUnnamed_2 = 4;
    #[c2rust::src_loc = "178:9"]
    pub type C2RustUnnamed_2 = std::ffi::c_uint;
    #[c2rust::src_loc = "187:5"]
    pub const HTML_PARSE_COMPACT: C2RustUnnamed_2 = 65536;
    #[c2rust::src_loc = "185:5"]
    pub const HTML_PARSE_NONET: C2RustUnnamed_2 = 2048;
    #[c2rust::src_loc = "184:5"]
    pub const HTML_PARSE_NOBLANKS: C2RustUnnamed_2 = 256;
    #[c2rust::src_loc = "183:5"]
    pub const HTML_PARSE_PEDANTIC: C2RustUnnamed_2 = 128;
    #[c2rust::src_loc = "182:5"]
    pub const HTML_PARSE_NOWARNING: C2RustUnnamed_2 = 64;
    #[c2rust::src_loc = "181:5"]
    pub const HTML_PARSE_NOERROR: C2RustUnnamed_2 = 32;
    #[c2rust::src_loc = "179:5"]
    pub const HTML_PARSE_RECOVER: C2RustUnnamed_2 = 1;
    #[c2rust::src_loc = "258:9"]
    pub type htmlStatus = std::ffi::c_uint;
    #[c2rust::src_loc = "263:3"]
    pub const HTML_REQUIRED: htmlStatus = 12;
    #[c2rust::src_loc = "262:3"]
    pub const HTML_VALID: htmlStatus = 4;
    #[c2rust::src_loc = "261:3"]
    pub const HTML_DEPRECATED: htmlStatus = 2;
    #[c2rust::src_loc = "260:3"]
    pub const HTML_INVALID: htmlStatus = 1;
    #[c2rust::src_loc = "259:3"]
    pub const HTML_NA: htmlStatus = 0;
    use super::parser_h::xmlParserNodeInfo;
    use super::tree_h::{
        xmlDocPtr, xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr,
        xmlSAXHandler, xmlSAXHandlerPtr,
    };
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:33"]
pub mod tree_h {
    #[c2rust::src_loc = "39:1"]
    pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
    #[c2rust::src_loc = "38:1"]
    pub type xmlParserCtxt = _xmlParserCtxt;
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
    #[c2rust::src_loc = "36:1"]
    pub type xmlParserInputPtr = *mut xmlParserInput;
    #[c2rust::src_loc = "35:1"]
    pub type xmlParserInput = _xmlParserInput;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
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
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "44:1"]
    pub type xmlSAXHandler = _xmlSAXHandler;
    #[c2rust::src_loc = "45:1"]
    pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
    #[c2rust::src_loc = "532:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "541:5"]
    pub const XML_DOC_HTML: C2RustUnnamed = 128;
    #[c2rust::src_loc = "540:5"]
    pub const XML_DOC_INTERNAL: C2RustUnnamed = 64;
    #[c2rust::src_loc = "538:5"]
    pub const XML_DOC_USERBUILT: C2RustUnnamed = 32;
    #[c2rust::src_loc = "537:5"]
    pub const XML_DOC_XINCLUDE: C2RustUnnamed = 16;
    #[c2rust::src_loc = "536:5"]
    pub const XML_DOC_DTDVALID: C2RustUnnamed = 8;
    #[c2rust::src_loc = "535:5"]
    pub const XML_DOC_OLD10: C2RustUnnamed = 4;
    #[c2rust::src_loc = "534:5"]
    pub const XML_DOC_NSVALID: C2RustUnnamed = 2;
    #[c2rust::src_loc = "533:5"]
    pub const XML_DOC_WELLFORMED: C2RustUnnamed = 1;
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
        #[c2rust::src_loc = "123:11"]
        pub fn xmlBufShrink(buf: xmlBufPtr, len: size_t) -> size_t;
        #[c2rust::src_loc = "751:11"]
        pub fn xmlCreateIntSubset(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "761:11"]
        pub fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "921:11"]
        pub fn xmlGetLastChild(parent: *const xmlNode) -> xmlNodePtr;
        #[c2rust::src_loc = "923:11"]
        pub fn xmlNodeIsText(node: *const xmlNode) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:33"]
pub mod parser_h {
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
    #[c2rust::src_loc = "1089:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "1114:5"]
    pub const XML_PARSE_BIG_LINES: C2RustUnnamed_1 = 4194304;
    #[c2rust::src_loc = "1113:5"]
    pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_1 = 2097152;
    #[c2rust::src_loc = "1112:5"]
    pub const XML_PARSE_OLDSAX: C2RustUnnamed_1 = 1048576;
    #[c2rust::src_loc = "1111:5"]
    pub const XML_PARSE_HUGE: C2RustUnnamed_1 = 524288;
    #[c2rust::src_loc = "1110:5"]
    pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_1 = 262144;
    #[c2rust::src_loc = "1109:5"]
    pub const XML_PARSE_OLD10: C2RustUnnamed_1 = 131072;
    #[c2rust::src_loc = "1106:5"]
    pub const XML_PARSE_COMPACT: C2RustUnnamed_1 = 65536;
    #[c2rust::src_loc = "1105:5"]
    pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_1 = 32768;
    #[c2rust::src_loc = "1104:5"]
    pub const XML_PARSE_NOCDATA: C2RustUnnamed_1 = 16384;
    #[c2rust::src_loc = "1103:5"]
    pub const XML_PARSE_NSCLEAN: C2RustUnnamed_1 = 8192;
    #[c2rust::src_loc = "1102:5"]
    pub const XML_PARSE_NODICT: C2RustUnnamed_1 = 4096;
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed_1 = 2048;
    #[c2rust::src_loc = "1100:5"]
    pub const XML_PARSE_XINCLUDE: C2RustUnnamed_1 = 1024;
    #[c2rust::src_loc = "1099:5"]
    pub const XML_PARSE_SAX1: C2RustUnnamed_1 = 512;
    #[c2rust::src_loc = "1098:5"]
    pub const XML_PARSE_NOBLANKS: C2RustUnnamed_1 = 256;
    #[c2rust::src_loc = "1097:5"]
    pub const XML_PARSE_PEDANTIC: C2RustUnnamed_1 = 128;
    #[c2rust::src_loc = "1096:5"]
    pub const XML_PARSE_NOWARNING: C2RustUnnamed_1 = 64;
    #[c2rust::src_loc = "1095:5"]
    pub const XML_PARSE_NOERROR: C2RustUnnamed_1 = 32;
    #[c2rust::src_loc = "1094:5"]
    pub const XML_PARSE_DTDVALID: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "1093:5"]
    pub const XML_PARSE_DTDATTR: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "1092:5"]
    pub const XML_PARSE_DTDLOAD: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "1091:5"]
    pub const XML_PARSE_NOENT: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "1090:5"]
    pub const XML_PARSE_RECOVER: C2RustUnnamed_1 = 1;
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
        #[c2rust::src_loc = "822:11"]
        pub fn xmlInitParser();
        #[c2rust::src_loc = "833:11"]
        pub fn xmlParserInputGrow(in_0: xmlParserInputPtr, len: std::ffi::c_int)
            -> std::ffi::c_int;
        #[c2rust::src_loc = "976:11"]
        pub fn xmlNewParserCtxt() -> xmlParserCtxtPtr;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:33"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
        #[c2rust::src_loc = "35:11"]
        pub fn xmlDictCreate() -> xmlDictPtr;
        #[c2rust::src_loc = "52:11"]
        pub fn xmlDictLookup(
            dict: xmlDictPtr,
            name: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "64:11"]
        pub fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:33"]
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
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed_0 = 5;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "36:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed_0 = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed_0 = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed_0 = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed_0 = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed_0 = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed_0 = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed_0 = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed_0 = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed_0 = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed_0 = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed_0 = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed_0 = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed_0 = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed_0 = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed_0 = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed_0 = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed_0 = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed_0 = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed_0 = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed_0 = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed_0 = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed_0 = 9;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed_0 = 8;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed_0 = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed_0 = 6;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed_0 = 0;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:33"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlHashFree(table: xmlHashTablePtr, f: xmlHashDeallocator);
        #[c2rust::src_loc = "114:11"]
        pub fn xmlHashDefaultDeallocator(entry: *mut std::ffi::c_void, name: *const xmlChar);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:33"]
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:33"]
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
    #[c2rust::src_loc = "70:5"]
    pub const XML_CHAR_ENCODING_8859_1: xmlCharEncoding = 10;
    #[c2rust::src_loc = "61:5"]
    pub const XML_CHAR_ENCODING_UTF8: xmlCharEncoding = 1;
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
    #[c2rust::src_loc = "60:5"]
    pub const XML_CHAR_ENCODING_NONE: xmlCharEncoding = 0;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CHAR_ENCODING_ERROR: xmlCharEncoding = -1;
    use super::iconv_h::iconv_t;
    extern "C" {
        #[c2rust::src_loc = "179:11"]
        pub fn xmlFindCharEncodingHandler(
            name: *const std::ffi::c_char,
        ) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "198:11"]
        pub fn xmlParseCharEncoding(name: *const std::ffi::c_char) -> xmlCharEncoding;
        #[c2rust::src_loc = "206:11"]
        pub fn xmlDetectCharEncoding(
            in_0: *const std::ffi::c_uchar,
            len: std::ffi::c_int,
        ) -> xmlCharEncoding;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:33"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:33"]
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
    #[c2rust::src_loc = "67:9"]
    pub const XML_CTXT_FINISH_DTD_0: std::ffi::c_uint = 0xabcd1234 as std::ffi::c_uint;
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:33"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:33"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:33"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:36"]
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
#[c2rust::header_src = "/usr/include/stdio.h:10"]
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
#[c2rust::header_src = "/usr/include/string.h:13"]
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
        #[c2rust::src_loc = "141:1"]
        pub fn strcpy(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "149:1"]
        pub fn strcat(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/ctype.h:15"]
pub mod ctype_h {
    #[inline]
    #[c2rust::src_loc = "212:1"]
    pub unsafe extern "C" fn toupper(mut __c: std::ffi::c_int) -> std::ffi::c_int {
        return if __c >= -(128 as std::ffi::c_int) && __c < 256 as std::ffi::c_int {
            *(*__ctype_toupper_loc()).offset(__c as isize)
        } else {
            __c
        };
    }
    use super::types_h::__int32_t;
    extern "C" {
        #[c2rust::src_loc = "83:1"]
        pub fn __ctype_toupper_loc() -> *mut *const __int32_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:33"]
pub mod SAX2_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "134:11"]
        pub fn xmlSAX2IgnorableWhitespace(
            ctx: *mut std::ffi::c_void,
            ch: *const xmlChar,
            len: std::ffi::c_int,
        );
        #[c2rust::src_loc = "164:11"]
        pub fn htmlDefaultSAXHandlerInit();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:33"]
pub mod globals_h {
    use super::parser_h::xmlSAXHandlerV1;
    use super::tree_h::xmlSAXLocator;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "265:11"]
        pub fn __htmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "316:11"]
        pub fn __xmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "324:11"]
        pub fn __xmlDefaultSAXLocator() -> *mut xmlSAXLocator;
        #[c2rust::src_loc = "400:11"]
        pub fn __xmlKeepBlanksDefaultValue() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "409:11"]
        pub fn __xmlLineNumbersDefaultValue() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:36"]
pub mod parserInternals_h {
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr};
    use super::tree_h::{
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "329:11"]
        pub fn xmlCreateMemoryParserCtxt(
            buffer: *const std::ffi::c_char,
            size: std::ffi::c_int,
        ) -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "336:11"]
        pub fn xmlSwitchEncoding(ctxt: xmlParserCtxtPtr, enc: xmlCharEncoding) -> std::ffi::c_int;
        #[c2rust::src_loc = "339:11"]
        pub fn xmlSwitchToEncoding(
            ctxt: xmlParserCtxtPtr,
            handler: xmlCharEncodingHandlerPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "360:11"]
        pub fn xmlNewStringInputStream(
            ctxt: xmlParserCtxtPtr,
            buffer: *const xmlChar,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "369:11"]
        pub fn xmlPopInput(ctxt: xmlParserCtxtPtr) -> xmlChar;
        #[c2rust::src_loc = "371:11"]
        pub fn xmlFreeInputStream(input: xmlParserInputPtr);
        #[c2rust::src_loc = "376:11"]
        pub fn xmlNewInputStream(ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr;
        #[c2rust::src_loc = "542:11"]
        pub fn nodePop(ctxt: xmlParserCtxtPtr) -> xmlNodePtr;
        #[c2rust::src_loc = "543:11"]
        pub fn inputPush(ctxt: xmlParserCtxtPtr, value: xmlParserInputPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "545:11"]
        pub fn inputPop(ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr;
        #[c2rust::src_loc = "563:11"]
        pub fn xmlCurrentChar(ctxt: xmlParserCtxtPtr, len: *mut std::ffi::c_int)
            -> std::ffi::c_int;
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:45"]
pub mod uri_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:47"]
pub mod buf_h {
    use super::__stddef_size_t_h::size_t;
    use super::tree_h::{xmlBuf, xmlBufPtr, xmlParserInput, xmlParserInputPtr};
    extern "C" {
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/enc.h:48"]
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
pub use self::__stddef_size_t_h::size_t;
use self::buf_h::{xmlBufGetInputBase, xmlBufResetInput, xmlBufSetInputBaseCur};
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
    xmlIsPubidChar_tab,
};
pub use self::ctype_h::{__ctype_toupper_loc, toupper};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictCreate, xmlDictLookup, xmlDictOwns, xmlDictPtr};
use self::enc_h::xmlCharEncInput;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, xmlDetectCharEncoding,
    xmlFindCharEncodingHandler, xmlParseCharEncoding, XML_CHAR_ENCODING_2022_JP,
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
use self::globals_h::{
    __htmlDefaultSAXHandler, __xmlDefaultSAXHandler, __xmlDefaultSAXLocator,
    __xmlKeepBlanksDefaultValue, __xmlLineNumbersDefaultValue, xmlFree, xmlMalloc, xmlMallocAtomic,
    xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashDeallocator, xmlHashDefaultDeallocator, xmlHashFree, xmlHashTable,
    xmlHashTablePtr,
};
pub use self::iconv_h::iconv_t;
use self::parserInternals_h::{
    inputPop, inputPush, nodePop, xmlCopyChar, xmlCreateMemoryParserCtxt, xmlCurrentChar,
    xmlFreeInputStream, xmlNewInputStream, xmlNewStringInputStream, xmlNextChar,
    xmlParserInputShrink, xmlPopInput, xmlSwitchEncoding, xmlSwitchToEncoding,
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
    startElementSAXFunc, unparsedEntityDeclSAXFunc, warningSAXFunc, xmlFreeParserCtxt,
    xmlInitNodeInfoSeq, xmlInitParser, xmlLoadExternalEntity, xmlNewIOInputStream,
    xmlNewParserCtxt, xmlParserAddNodeInfo, xmlParserInputDeallocate, xmlParserInputGrow,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoPtr,
    xmlParserNodeInfoSeq, xmlParserNodeInfoSeqPtr, xmlSAXHandlerV1, C2RustUnnamed_1,
    XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT,
    XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE,
    XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI,
    XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG,
    XML_PARSER_SYSTEM_LITERAL, XML_PARSE_BIG_LINES, XML_PARSE_COMPACT, XML_PARSE_DOM,
    XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD, XML_PARSE_DTDVALID, XML_PARSE_HUGE, XML_PARSE_IGNORE_ENC,
    XML_PARSE_NOBASEFIX, XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA, XML_PARSE_NODICT, XML_PARSE_NOENT,
    XML_PARSE_NOERROR, XML_PARSE_NONET, XML_PARSE_NOWARNING, XML_PARSE_NOXINCNODE,
    XML_PARSE_NSCLEAN, XML_PARSE_OLD10, XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC, XML_PARSE_PUSH_DOM,
    XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_RECOVER, XML_PARSE_SAX, XML_PARSE_SAX1,
    XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE,
};
use self::stdio_h::snprintf;
use self::string_h::{memcpy, memset, strcat, strcpy, strlen};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufContent, xmlBufPtr, xmlBufShrink,
    xmlBufUse, xmlCreateIntSubset, xmlDoc, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent,
    xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlFreeDoc, xmlGetIntSubset, xmlGetLastChild,
    xmlNode, xmlNodeIsText, xmlNodePtr, xmlNs, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr,
    xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr,
    xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocator, xmlSAXLocatorPtr, C2RustUnnamed,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DOC_DTDVALID, XML_DOC_HTML, XML_DOC_INTERNAL,
    XML_DOC_NSVALID, XML_DOC_OLD10, XML_DOC_USERBUILT, XML_DOC_WELLFORMED, XML_DOC_XINCLUDE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START,
};
pub use self::types_h::__int32_t;
use self::uri_h::xmlCanonicPath;
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidState, xmlValidityErrorFunc,
    xmlValidityWarningFunc, XML_CTXT_FINISH_DTD_0,
};
pub use self::xmlIO_h::{
    _xmlParserInputBuffer, xmlAllocParserInputBuffer, xmlFreeParserInputBuffer,
    xmlInputCloseCallback, xmlInputReadCallback, xmlParserGetDirectory,
    xmlParserInputBufferCreateFd, xmlParserInputBufferCreateIO, xmlParserInputBufferCreateMem,
    xmlParserInputBufferPush,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc,
    xmlParserErrors, xmlParserValidityError, xmlParserValidityWarning, xmlStructuredErrorFunc,
    C2RustUnnamed_0, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT, XML_C14N_CREATE_STACK,
    XML_C14N_INVALID_NODE, XML_C14N_RELATIVE_NAMESPACE, XML_C14N_REQUIRES_UTF8,
    XML_C14N_UNKNOW_NODE, XML_CATALOG_ENTRY_BROKEN, XML_CATALOG_MISSING_ATTR,
    XML_CATALOG_NOT_CATALOG, XML_CATALOG_PREFER_VALUE, XML_CATALOG_RECURSION,
    XML_CHECK_ENTITY_TYPE, XML_CHECK_FOUND_ATTRIBUTE, XML_CHECK_FOUND_CDATA,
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcasecmp, xmlStrcasestr, xmlStrcmp, xmlStrdup, xmlStrlen,
    xmlStrncasecmp, xmlStrndup,
};
pub use self::HTMLparser_h::{
    _htmlElemDesc, _htmlEntityDesc, htmlDocPtr, htmlElemDesc, htmlElemDescPtr, htmlEntityDesc,
    htmlEntityDescPtr, htmlNodePtr, htmlParserCtxt, htmlParserCtxtPtr, htmlParserInput,
    htmlParserInputPtr, htmlParserNodeInfo, htmlSAXHandler, htmlSAXHandlerPtr, htmlStatus,
    C2RustUnnamed_2, HTML_DEPRECATED, HTML_INVALID, HTML_NA, HTML_PARSE_COMPACT,
    HTML_PARSE_IGNORE_ENC, HTML_PARSE_NOBLANKS, HTML_PARSE_NODEFDTD, HTML_PARSE_NOERROR,
    HTML_PARSE_NOIMPLIED, HTML_PARSE_NONET, HTML_PARSE_NOWARNING, HTML_PARSE_PEDANTIC,
    HTML_PARSE_RECOVER, HTML_REQUIRED, HTML_VALID,
};
use self::SAX2_h::{htmlDefaultSAXHandlerInit, xmlSAX2IgnorableWhitespace};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1194:9"]
pub struct elementPriority {
    pub name: *const std::ffi::c_char,
    pub priority: std::ffi::c_int,
}
#[c2rust::src_loc = "51:9"]
pub const HTML_PARSER_BIG_BUFFER_SIZE: std::ffi::c_int = 1000 as std::ffi::c_int;
#[c2rust::src_loc = "52:9"]
pub const HTML_PARSER_BUFFER_SIZE: std::ffi::c_int = 100 as std::ffi::c_int;
#[c2rust::src_loc = "57:12"]
static mut htmlOmittedDefaultValue: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "76:1"]
unsafe extern "C" fn htmlErrMemory(mut ctxt: xmlParserCtxtPtr, mut extra: *const std::ffi::c_char) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = XML_ERR_NO_MEMORY as std::ffi::c_int;
        (*ctxt).instate = XML_PARSER_EOF;
        (*ctxt).disableSAX = 1 as std::ffi::c_int;
    }
    if !extra.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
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
            ctxt as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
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
#[c2rust::src_loc = "108:1"]
unsafe extern "C" fn htmlParseErr(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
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
        XML_FROM_HTML as std::ffi::c_int,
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
        str1,
        str2,
    );
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
    }
}
#[c2rust::src_loc = "135:1"]
unsafe extern "C" fn htmlParseErrInt(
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
        XML_FROM_HTML as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_ERROR,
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
    }
}
#[c2rust::src_loc = "166:1"]
unsafe extern "C" fn htmlnamePush(
    mut ctxt: htmlParserCtxtPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    if (*ctxt).html < 3 as std::ffi::c_int
        && xmlStrEqual(
            value,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        (*ctxt).html = 3 as std::ffi::c_int;
    }
    if (*ctxt).html < 10 as std::ffi::c_int
        && xmlStrEqual(
            value,
            b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        (*ctxt).html = 10 as std::ffi::c_int;
    }
    if (*ctxt).nameNr >= (*ctxt).nameMax {
        (*ctxt).nameMax *= 2 as std::ffi::c_int;
        (*ctxt).nameTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nameTab as *mut *mut xmlChar as *mut std::ffi::c_void,
            ((*ctxt).nameMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*const xmlChar>() as size_t),
        ) as *mut *const xmlChar;
        if ((*ctxt).nameTab).is_null() {
            htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
            return 0 as std::ffi::c_int;
        }
    }
    let ref mut fresh0 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh0 = value;
    (*ctxt).name = value;
    let fresh1 = (*ctxt).nameNr;
    (*ctxt).nameNr = (*ctxt).nameNr + 1;
    return fresh1;
}
#[c2rust::src_loc = "196:1"]
unsafe extern "C" fn htmlnamePop(mut ctxt: htmlParserCtxtPtr) -> *const xmlChar {
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if (*ctxt).nameNr <= 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    (*ctxt).nameNr -= 1;
    (*ctxt).nameNr;
    if (*ctxt).nameNr < 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    if (*ctxt).nameNr > 0 as std::ffi::c_int {
        (*ctxt).name = *((*ctxt).nameTab).offset(((*ctxt).nameNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).name = 0 as *const xmlChar;
    }
    ret = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    let ref mut fresh2 = *((*ctxt).nameTab).offset((*ctxt).nameNr as isize);
    *fresh2 = 0 as *const xmlChar;
    return ret;
}
#[c2rust::src_loc = "224:1"]
unsafe extern "C" fn htmlNodeInfoPush(
    mut ctxt: htmlParserCtxtPtr,
    mut value: *mut htmlParserNodeInfo,
) -> std::ffi::c_int {
    if (*ctxt).nodeInfoNr >= (*ctxt).nodeInfoMax {
        if (*ctxt).nodeInfoMax == 0 as std::ffi::c_int {
            (*ctxt).nodeInfoMax = 5 as std::ffi::c_int;
        }
        (*ctxt).nodeInfoMax *= 2 as std::ffi::c_int;
        (*ctxt).nodeInfoTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).nodeInfoTab as *mut htmlParserNodeInfo as *mut std::ffi::c_void,
            ((*ctxt).nodeInfoMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlParserNodeInfo>() as size_t),
        ) as *mut htmlParserNodeInfo as *mut xmlParserNodeInfo;
        if ((*ctxt).nodeInfoTab).is_null() {
            htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
            return 0 as std::ffi::c_int;
        }
    }
    *((*ctxt).nodeInfoTab).offset((*ctxt).nodeInfoNr as isize) = *value as xmlParserNodeInfo;
    (*ctxt).nodeInfo =
        &mut *((*ctxt).nodeInfoTab).offset((*ctxt).nodeInfoNr as isize) as *mut xmlParserNodeInfo;
    let fresh3 = (*ctxt).nodeInfoNr;
    (*ctxt).nodeInfoNr = (*ctxt).nodeInfoNr + 1;
    return fresh3;
}
#[c2rust::src_loc = "253:1"]
unsafe extern "C" fn htmlNodeInfoPop(mut ctxt: htmlParserCtxtPtr) -> *mut htmlParserNodeInfo {
    if (*ctxt).nodeInfoNr <= 0 as std::ffi::c_int {
        return 0 as *mut htmlParserNodeInfo;
    }
    (*ctxt).nodeInfoNr -= 1;
    (*ctxt).nodeInfoNr;
    if (*ctxt).nodeInfoNr < 0 as std::ffi::c_int {
        return 0 as *mut htmlParserNodeInfo;
    }
    if (*ctxt).nodeInfoNr > 0 as std::ffi::c_int {
        (*ctxt).nodeInfo = &mut *((*ctxt).nodeInfoTab)
            .offset(((*ctxt).nodeInfoNr - 1 as std::ffi::c_int) as isize)
            as *mut xmlParserNodeInfo;
    } else {
        (*ctxt).nodeInfo = 0 as *mut xmlParserNodeInfo;
    }
    return &mut *((*ctxt).nodeInfoTab).offset((*ctxt).nodeInfoNr as isize)
        as *mut htmlParserNodeInfo;
}
#[c2rust::src_loc = "363:1"]
unsafe extern "C" fn htmlFindEncoding(mut ctxt: xmlParserCtxtPtr) -> *mut xmlChar {
    let mut start: *const xmlChar = 0 as *const xmlChar;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut end: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null()
        || ((*ctxt).input).is_null()
        || !((*(*ctxt).input).encoding).is_null()
        || ((*(*ctxt).input).buf).is_null()
        || !((*(*(*ctxt).input).buf).encoder).is_null()
    {
        return 0 as *mut xmlChar;
    }
    if ((*(*ctxt).input).cur).is_null() || ((*(*ctxt).input).end).is_null() {
        return 0 as *mut xmlChar;
    }
    start = (*(*ctxt).input).cur;
    end = (*(*ctxt).input).end;
    if *end as std::ffi::c_int != 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    cur = xmlStrcasestr(
        start,
        b"HTTP-EQUIV\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    cur = xmlStrcasestr(
        cur,
        b"CONTENT\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    cur = xmlStrcasestr(
        cur,
        b"CHARSET=\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    cur = cur.offset(8 as std::ffi::c_int as isize);
    start = cur;
    while *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == ':' as i32
        || *cur as std::ffi::c_int == '/' as i32
    {
        cur = cur.offset(1);
        cur;
    }
    if cur == start {
        return 0 as *mut xmlChar;
    }
    return xmlStrndup(
        start,
        cur.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
    );
}
#[c2rust::src_loc = "415:1"]
unsafe extern "C" fn htmlCurrentChar(
    mut ctxt: xmlParserCtxtPtr,
    mut len: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*ctxt).token != 0 as std::ffi::c_int {
        *len = 0 as std::ffi::c_int;
        return (*ctxt).token;
    }
    if (*ctxt).charset == XML_CHAR_ENCODING_UTF8 as std::ffi::c_int {
        let mut cur: *const std::ffi::c_uchar = (*(*ctxt).input).cur as *const std::ffi::c_uchar;
        let mut c: std::ffi::c_uchar = 0;
        let mut val: std::ffi::c_uint = 0;
        c = *cur;
        if c as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
            if *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                cur = (*(*ctxt).input).cur as *const std::ffi::c_uchar;
            }
            if !(*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int)
            {
                if c as std::ffi::c_int & 0xe0 as std::ffi::c_int == 0xe0 as std::ffi::c_int {
                    if *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                    {
                        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                        cur = (*(*ctxt).input).cur as *const std::ffi::c_uchar;
                    }
                    if *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xc0 as std::ffi::c_int
                        != 0x80 as std::ffi::c_int
                    {
                        current_block = 4813906337242646784;
                    } else if c as std::ffi::c_int & 0xf0 as std::ffi::c_int
                        == 0xf0 as std::ffi::c_int
                    {
                        if *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            == 0 as std::ffi::c_int
                        {
                            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                            cur = (*(*ctxt).input).cur as *const std::ffi::c_uchar;
                        }
                        if c as std::ffi::c_int & 0xf8 as std::ffi::c_int != 0xf0 as std::ffi::c_int
                            || *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0xc0 as std::ffi::c_int
                                != 0x80 as std::ffi::c_int
                        {
                            current_block = 4813906337242646784;
                        } else {
                            *len = 4 as std::ffi::c_int;
                            val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x7 as std::ffi::c_int)
                                << 18 as std::ffi::c_int)
                                as std::ffi::c_uint;
                            val |= ((*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x3f as std::ffi::c_int)
                                << 12 as std::ffi::c_int)
                                as std::ffi::c_uint;
                            val |= ((*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x3f as std::ffi::c_int)
                                << 6 as std::ffi::c_int)
                                as std::ffi::c_uint;
                            val |= (*cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x3f as std::ffi::c_int)
                                as std::ffi::c_uint;
                            current_block = 11636175345244025579;
                        }
                    } else {
                        *len = 3 as std::ffi::c_int;
                        val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0xf as std::ffi::c_int)
                            << 12 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        val |= ((*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            << 6 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        val |= (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            as std::ffi::c_uint;
                        current_block = 11636175345244025579;
                    }
                } else {
                    *len = 2 as std::ffi::c_int;
                    val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x1f as std::ffi::c_int)
                        << 6 as std::ffi::c_int) as std::ffi::c_uint;
                    val |= (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int) as std::ffi::c_uint;
                    current_block = 11636175345244025579;
                }
                match current_block {
                    4813906337242646784 => {}
                    _ => {
                        if if val < 0x100 as std::ffi::c_uint {
                            (0x9 as std::ffi::c_uint <= val && val <= 0xa as std::ffi::c_uint
                                || val == 0xd as std::ffi::c_uint
                                || 0x20 as std::ffi::c_uint <= val)
                                as std::ffi::c_int
                        } else {
                            (0x100 as std::ffi::c_uint <= val && val <= 0xd7ff as std::ffi::c_uint
                                || 0xe000 as std::ffi::c_uint <= val
                                    && val <= 0xfffd as std::ffi::c_uint
                                || 0x10000 as std::ffi::c_uint <= val
                                    && val <= 0x10ffff as std::ffi::c_uint)
                                as std::ffi::c_int
                        } == 0
                        {
                            htmlParseErrInt(
                                ctxt,
                                XML_ERR_INVALID_CHAR,
                                b"Char 0x%X out of allowed range\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                val as std::ffi::c_int,
                            );
                        }
                        return val as std::ffi::c_int;
                    }
                }
            }
            let mut buffer: [std::ffi::c_char; 150] = [0; 150];
            if ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
                >= 4 as std::ffi::c_long
            {
                snprintf(
                    buffer.as_mut_ptr(),
                    149 as size_t,
                    b"Bytes: 0x%02X 0x%02X 0x%02X 0x%02X\n\0" as *const u8
                        as *const std::ffi::c_char,
                    *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int,
                    *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int,
                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int,
                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int,
                );
            } else {
                snprintf(
                    buffer.as_mut_ptr(),
                    149 as size_t,
                    b"Bytes: 0x%02X\n\0" as *const u8 as *const std::ffi::c_char,
                    *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int,
                );
            }
            htmlParseErr(
                ctxt,
                XML_ERR_INVALID_ENCODING,
                b"Input is not proper UTF-8, indicate encoding !\n\0" as *const u8
                    as *const std::ffi::c_char,
                buffer.as_mut_ptr() as *mut xmlChar,
                0 as *const xmlChar,
            );
            (*ctxt).charset = XML_CHAR_ENCODING_8859_1 as std::ffi::c_int;
            *len = 1 as std::ffi::c_int;
            return *(*(*ctxt).input).cur as std::ffi::c_int;
        } else {
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int
                && (*(*ctxt).input).cur < (*(*ctxt).input).end
            {
                htmlParseErrInt(
                    ctxt,
                    XML_ERR_INVALID_CHAR,
                    b"Char 0x%X out of allowed range\n\0" as *const u8 as *const std::ffi::c_char,
                    0 as std::ffi::c_int,
                );
                *len = 1 as std::ffi::c_int;
                return ' ' as i32;
            }
            *len = 1 as std::ffi::c_int;
            return *(*(*ctxt).input).cur as std::ffi::c_int;
        }
    } else {
        *len = 1 as std::ffi::c_int;
        if (*(*(*ctxt).input).cur as std::ffi::c_int) < 0x80 as std::ffi::c_int {
            return *(*(*ctxt).input).cur as std::ffi::c_int;
        }
        let mut guess: *mut xmlChar = 0 as *mut xmlChar;
        let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        guess = htmlFindEncoding(ctxt);
        if guess.is_null() {
            xmlSwitchEncoding(ctxt, XML_CHAR_ENCODING_8859_1);
        } else {
            if !((*(*ctxt).input).encoding).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*(*ctxt).input).encoding as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*(*ctxt).input).encoding = guess;
            handler = xmlFindCharEncodingHandler(guess as *const std::ffi::c_char);
            if !handler.is_null() {
                xmlSwitchToEncoding(ctxt, handler);
            } else {
                htmlParseErr(
                    ctxt,
                    XML_ERR_INVALID_ENCODING,
                    b"Unsupported encoding %s\0" as *const u8 as *const std::ffi::c_char,
                    guess,
                    0 as *const xmlChar,
                );
            }
        }
        (*ctxt).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
        return xmlCurrentChar(ctxt, len);
    };
}
#[c2rust::src_loc = "574:1"]
unsafe extern "C" fn htmlSkipBlankChars(mut ctxt: xmlParserCtxtPtr) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    while *(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int
            && xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int) <= 0 as std::ffi::c_int
        {
            xmlPopInput(ctxt);
        } else {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1);
            (*(*ctxt).input).cur;
            (*ctxt).nbChars += 1;
            (*ctxt).nbChars;
            if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
        }
        res += 1;
        res;
    }
    return res;
}
#[c2rust::src_loc = "644:26"]
static mut html_flow: [*const std::ffi::c_char; 64] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "645:26"]
static mut html_inline: [*const std::ffi::c_char; 40] = [
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "648:26"]
static mut html_pcdata: [*const std::ffi::c_char; 1] = [0 as *const std::ffi::c_char];
#[c2rust::src_loc = "667:26"]
static mut html_attrs: [*const std::ffi::c_char; 16] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "668:26"]
static mut core_i18n_attrs: [*const std::ffi::c_char; 7] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "669:26"]
static mut core_attrs: [*const std::ffi::c_char; 5] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "670:26"]
static mut i18n_attrs: [*const std::ffi::c_char; 3] = [
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "674:26"]
static mut a_attrs: [*const std::ffi::c_char; 29] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"charset\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"href\0" as *const u8 as *const std::ffi::c_char,
    b"hreflang\0" as *const u8 as *const std::ffi::c_char,
    b"rel\0" as *const u8 as *const std::ffi::c_char,
    b"rev\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"shape\0" as *const u8 as *const std::ffi::c_char,
    b"coords\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "677:26"]
static mut target_attr: [*const std::ffi::c_char; 2] = [
    b"target\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "678:26"]
static mut rows_cols_attr: [*const std::ffi::c_char; 3] = [
    b"rows\0" as *const u8 as *const std::ffi::c_char,
    b"cols\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "679:26"]
static mut alt_attr: [*const std::ffi::c_char; 2] = [
    b"alt\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "680:26"]
static mut src_alt_attrs: [*const std::ffi::c_char; 3] = [
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"alt\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "681:26"]
static mut href_attrs: [*const std::ffi::c_char; 2] = [
    b"href\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "682:26"]
static mut clear_attrs: [*const std::ffi::c_char; 2] = [
    b"clear\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "683:26"]
static mut inline_p: [*const std::ffi::c_char; 41] = [
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "685:26"]
static mut flow_param: [*const std::ffi::c_char; 65] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"param\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "686:26"]
static mut applet_attrs: [*const std::ffi::c_char; 14] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"codebase\0" as *const u8 as *const std::ffi::c_char,
    b"archive\0" as *const u8 as *const std::ffi::c_char,
    b"alt\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"hspace\0" as *const u8 as *const std::ffi::c_char,
    b"vspace\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "689:26"]
static mut area_attrs: [*const std::ffi::c_char; 9] = [
    b"shape\0" as *const u8 as *const std::ffi::c_char,
    b"coords\0" as *const u8 as *const std::ffi::c_char,
    b"href\0" as *const u8 as *const std::ffi::c_char,
    b"nohref\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "691:26"]
static mut basefont_attrs: [*const std::ffi::c_char; 5] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"size\0" as *const u8 as *const std::ffi::c_char,
    b"color\0" as *const u8 as *const std::ffi::c_char,
    b"face\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "693:26"]
static mut quote_attrs: [*const std::ffi::c_char; 17] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "694:26"]
static mut body_contents: [*const std::ffi::c_char; 66] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"ins\0" as *const u8 as *const std::ffi::c_char,
    b"del\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "695:26"]
static mut body_attrs: [*const std::ffi::c_char; 18] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"onload\0" as *const u8 as *const std::ffi::c_char,
    b"onunload\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "696:26"]
static mut body_depr: [*const std::ffi::c_char; 7] = [
    b"background\0" as *const u8 as *const std::ffi::c_char,
    b"bgcolor\0" as *const u8 as *const std::ffi::c_char,
    b"text\0" as *const u8 as *const std::ffi::c_char,
    b"link\0" as *const u8 as *const std::ffi::c_char,
    b"vlink\0" as *const u8 as *const std::ffi::c_char,
    b"alink\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "698:26"]
static mut button_attrs: [*const std::ffi::c_char; 24] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"value\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "702:26"]
static mut col_attrs: [*const std::ffi::c_char; 22] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"char\0" as *const u8 as *const std::ffi::c_char,
    b"charoff\0" as *const u8 as *const std::ffi::c_char,
    b"valign\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "703:26"]
static mut col_elt: [*const std::ffi::c_char; 2] = [
    b"col\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "704:26"]
static mut edit_attrs: [*const std::ffi::c_char; 18] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"datetime\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "705:26"]
static mut compact_attrs: [*const std::ffi::c_char; 17] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"compact\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "706:26"]
static mut dl_contents: [*const std::ffi::c_char; 3] = [
    b"dt\0" as *const u8 as *const std::ffi::c_char,
    b"dd\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "707:26"]
static mut compact_attr: [*const std::ffi::c_char; 2] = [
    b"compact\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "708:26"]
static mut label_attr: [*const std::ffi::c_char; 2] = [
    b"label\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "709:26"]
static mut fieldset_contents: [*const std::ffi::c_char; 64] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"legend\0" as *const u8 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "710:26"]
static mut font_attrs: [*const std::ffi::c_char; 10] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"size\0" as *const u8 as *const std::ffi::c_char,
    b"color\0" as *const u8 as *const std::ffi::c_char,
    b"face\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "711:26"]
static mut form_contents: [*const std::ffi::c_char; 62] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "712:26"]
static mut form_attrs: [*const std::ffi::c_char; 23] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"method\0" as *const u8 as *const std::ffi::c_char,
    b"enctype\0" as *const u8 as *const std::ffi::c_char,
    b"accept\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"onsubmit\0" as *const u8 as *const std::ffi::c_char,
    b"onreset\0" as *const u8 as *const std::ffi::c_char,
    b"accept-charset\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "713:26"]
static mut frame_attrs: [*const std::ffi::c_char; 13] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"longdesc\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"frameborder\0" as *const u8 as *const std::ffi::c_char,
    b"marginwidth\0" as *const u8 as *const std::ffi::c_char,
    b"marginheight\0" as *const u8 as *const std::ffi::c_char,
    b"noresize\0" as *const u8 as *const std::ffi::c_char,
    b"scrolling\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "714:26"]
static mut frameset_attrs: [*const std::ffi::c_char; 9] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"rows\0" as *const u8 as *const std::ffi::c_char,
    b"cols\0" as *const u8 as *const std::ffi::c_char,
    b"onload\0" as *const u8 as *const std::ffi::c_char,
    b"onunload\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "715:26"]
static mut frameset_contents: [*const std::ffi::c_char; 4] = [
    b"frameset\0" as *const u8 as *const std::ffi::c_char,
    b"frame\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "716:26"]
static mut head_attrs: [*const std::ffi::c_char; 4] = [
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"profile\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "717:26"]
static mut head_contents: [*const std::ffi::c_char; 9] = [
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"base\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"meta\0" as *const u8 as *const std::ffi::c_char,
    b"link\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "718:26"]
static mut hr_depr: [*const std::ffi::c_char; 5] = [
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"noshade\0" as *const u8 as *const std::ffi::c_char,
    b"size\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "719:26"]
static mut version_attr: [*const std::ffi::c_char; 2] = [
    b"version\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "720:26"]
static mut html_content: [*const std::ffi::c_char; 4] = [
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"body\0" as *const u8 as *const std::ffi::c_char,
    b"frameset\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "721:26"]
static mut iframe_attrs: [*const std::ffi::c_char; 15] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"longdesc\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"frameborder\0" as *const u8 as *const std::ffi::c_char,
    b"marginwidth\0" as *const u8 as *const std::ffi::c_char,
    b"marginheight\0" as *const u8 as *const std::ffi::c_char,
    b"scrolling\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "722:26"]
static mut img_attrs: [*const std::ffi::c_char; 22] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"longdesc\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"usemap\0" as *const u8 as *const std::ffi::c_char,
    b"ismap\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "723:26"]
static mut embed_attrs: [*const std::ffi::c_char; 23] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"alt\0" as *const u8 as *const std::ffi::c_char,
    b"border\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"codebase\0" as *const u8 as *const std::ffi::c_char,
    b"frameborder\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    b"hidden\0" as *const u8 as *const std::ffi::c_char,
    b"hspace\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"palette\0" as *const u8 as *const std::ffi::c_char,
    b"pluginspace\0" as *const u8 as *const std::ffi::c_char,
    b"pluginurl\0" as *const u8 as *const std::ffi::c_char,
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"units\0" as *const u8 as *const std::ffi::c_char,
    b"vspace\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "724:26"]
static mut input_attrs: [*const std::ffi::c_char; 35] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"value\0" as *const u8 as *const std::ffi::c_char,
    b"checked\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    b"readonly\0" as *const u8 as *const std::ffi::c_char,
    b"size\0" as *const u8 as *const std::ffi::c_char,
    b"maxlength\0" as *const u8 as *const std::ffi::c_char,
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"alt\0" as *const u8 as *const std::ffi::c_char,
    b"usemap\0" as *const u8 as *const std::ffi::c_char,
    b"ismap\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    b"onselect\0" as *const u8 as *const std::ffi::c_char,
    b"onchange\0" as *const u8 as *const std::ffi::c_char,
    b"accept\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "725:26"]
static mut prompt_attrs: [*const std::ffi::c_char; 8] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"prompt\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "726:26"]
static mut label_attrs: [*const std::ffi::c_char; 20] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"for\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "727:26"]
static mut legend_attrs: [*const std::ffi::c_char; 17] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "728:26"]
static mut align_attr: [*const std::ffi::c_char; 2] = [
    b"align\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "729:26"]
static mut link_attrs: [*const std::ffi::c_char; 23] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"charset\0" as *const u8 as *const std::ffi::c_char,
    b"href\0" as *const u8 as *const std::ffi::c_char,
    b"hreflang\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"rel\0" as *const u8 as *const std::ffi::c_char,
    b"rev\0" as *const u8 as *const std::ffi::c_char,
    b"media\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "730:26"]
static mut map_contents: [*const std::ffi::c_char; 26] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"area\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "731:26"]
static mut name_attr: [*const std::ffi::c_char; 2] = [
    b"name\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "732:26"]
static mut action_attr: [*const std::ffi::c_char; 2] = [
    b"action\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "733:26"]
static mut blockli_elt: [*const std::ffi::c_char; 26] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"li\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "734:26"]
static mut meta_attrs: [*const std::ffi::c_char; 7] = [
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"http-equiv\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"scheme\0" as *const u8 as *const std::ffi::c_char,
    b"charset\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "735:26"]
static mut content_attr: [*const std::ffi::c_char; 2] = [
    b"content\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "736:26"]
static mut type_attr: [*const std::ffi::c_char; 2] = [
    b"type\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "737:26"]
static mut noframes_content: [*const std::ffi::c_char; 65] = [
    b"body\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "738:26"]
static mut object_contents: [*const std::ffi::c_char; 65] = [
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"isindex\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"embed\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"basefont\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"input\0" as *const u8 as *const std::ffi::c_char,
    b"select\0" as *const u8 as *const std::ffi::c_char,
    b"textarea\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"param\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "739:26"]
static mut object_attrs: [*const std::ffi::c_char; 29] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"declare\0" as *const u8 as *const std::ffi::c_char,
    b"classid\0" as *const u8 as *const std::ffi::c_char,
    b"codebase\0" as *const u8 as *const std::ffi::c_char,
    b"data\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"codetype\0" as *const u8 as *const std::ffi::c_char,
    b"archive\0" as *const u8 as *const std::ffi::c_char,
    b"standby\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"usemap\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "740:26"]
static mut object_depr: [*const std::ffi::c_char; 5] = [
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"border\0" as *const u8 as *const std::ffi::c_char,
    b"hspace\0" as *const u8 as *const std::ffi::c_char,
    b"vspace\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "741:26"]
static mut ol_attrs: [*const std::ffi::c_char; 4] = [
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"compact\0" as *const u8 as *const std::ffi::c_char,
    b"start\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "742:26"]
static mut option_elt: [*const std::ffi::c_char; 2] = [
    b"option\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "743:26"]
static mut optgroup_attrs: [*const std::ffi::c_char; 17] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "744:26"]
static mut option_attrs: [*const std::ffi::c_char; 20] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"selected\0" as *const u8 as *const std::ffi::c_char,
    b"value\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "745:26"]
static mut param_attrs: [*const std::ffi::c_char; 5] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"value\0" as *const u8 as *const std::ffi::c_char,
    b"valuetype\0" as *const u8 as *const std::ffi::c_char,
    b"type\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "746:26"]
static mut width_attr: [*const std::ffi::c_char; 2] = [
    b"width\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "747:26"]
static mut pre_content: [*const std::ffi::c_char; 25] = [
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "748:26"]
static mut script_attrs: [*const std::ffi::c_char; 6] = [
    b"charset\0" as *const u8 as *const std::ffi::c_char,
    b"src\0" as *const u8 as *const std::ffi::c_char,
    b"defer\0" as *const u8 as *const std::ffi::c_char,
    b"event\0" as *const u8 as *const std::ffi::c_char,
    b"for\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "749:26"]
static mut language_attr: [*const std::ffi::c_char; 2] = [
    b"language\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "750:26"]
static mut select_content: [*const std::ffi::c_char; 3] = [
    b"optgroup\0" as *const u8 as *const std::ffi::c_char,
    b"option\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "751:26"]
static mut select_attrs: [*const std::ffi::c_char; 24] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"size\0" as *const u8 as *const std::ffi::c_char,
    b"multiple\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    b"onchange\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "752:26"]
static mut style_attrs: [*const std::ffi::c_char; 5] = [
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"media\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "753:26"]
static mut table_attrs: [*const std::ffi::c_char; 24] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"summary\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"border\0" as *const u8 as *const std::ffi::c_char,
    b"frame\0" as *const u8 as *const std::ffi::c_char,
    b"rules\0" as *const u8 as *const std::ffi::c_char,
    b"cellspacing\0" as *const u8 as *const std::ffi::c_char,
    b"cellpadding\0" as *const u8 as *const std::ffi::c_char,
    b"datapagesize\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "754:26"]
static mut table_depr: [*const std::ffi::c_char; 3] = [
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"bgcolor\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "755:26"]
static mut table_contents: [*const std::ffi::c_char; 8] = [
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"thead\0" as *const u8 as *const std::ffi::c_char,
    b"tfoot\0" as *const u8 as *const std::ffi::c_char,
    b"tbody\0" as *const u8 as *const std::ffi::c_char,
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "756:26"]
static mut tr_elt: [*const std::ffi::c_char; 2] = [
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "757:26"]
static mut talign_attrs: [*const std::ffi::c_char; 20] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"char\0" as *const u8 as *const std::ffi::c_char,
    b"charoff\0" as *const u8 as *const std::ffi::c_char,
    b"valign\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "758:26"]
static mut th_td_depr: [*const std::ffi::c_char; 5] = [
    b"nowrap\0" as *const u8 as *const std::ffi::c_char,
    b"bgcolor\0" as *const u8 as *const std::ffi::c_char,
    b"width\0" as *const u8 as *const std::ffi::c_char,
    b"height\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "759:26"]
static mut th_td_attr: [*const std::ffi::c_char; 26] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"axis\0" as *const u8 as *const std::ffi::c_char,
    b"headers\0" as *const u8 as *const std::ffi::c_char,
    b"scope\0" as *const u8 as *const std::ffi::c_char,
    b"rowspan\0" as *const u8 as *const std::ffi::c_char,
    b"colspan\0" as *const u8 as *const std::ffi::c_char,
    b"align\0" as *const u8 as *const std::ffi::c_char,
    b"char\0" as *const u8 as *const std::ffi::c_char,
    b"charoff\0" as *const u8 as *const std::ffi::c_char,
    b"valign\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "760:26"]
static mut textarea_attrs: [*const std::ffi::c_char; 25] = [
    b"id\0" as *const u8 as *const std::ffi::c_char,
    b"class\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"lang\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"name\0" as *const u8 as *const std::ffi::c_char,
    b"disabled\0" as *const u8 as *const std::ffi::c_char,
    b"readonly\0" as *const u8 as *const std::ffi::c_char,
    b"tabindex\0" as *const u8 as *const std::ffi::c_char,
    b"accesskey\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    b"onselect\0" as *const u8 as *const std::ffi::c_char,
    b"onchange\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "761:26"]
static mut tr_contents: [*const std::ffi::c_char; 3] = [
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "762:26"]
static mut bgcolor_attr: [*const std::ffi::c_char; 2] = [
    b"bgcolor\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "763:26"]
static mut li_elt: [*const std::ffi::c_char; 2] = [
    b"li\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "764:26"]
static mut ul_depr: [*const std::ffi::c_char; 3] = [
    b"type\0" as *const u8 as *const std::ffi::c_char,
    b"compact\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "765:26"]
static mut dir_attr: [*const std::ffi::c_char; 2] = [
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "770:1"]
static mut html40ElementTable: [htmlElemDesc; 92] = unsafe {
    [
        {
            let mut init = _htmlElemDesc {
                name: b"a\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"anchor \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: a_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: target_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"abbr\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"abbreviated form\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"acronym\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"address\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"information on author \0" as *const u8 as *const std::ffi::c_char,
                subelts: inline_p.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"applet\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"java applet \0" as *const u8 as *const std::ffi::c_char,
                subelts: flow_param.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: applet_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"area\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"client-side image map area \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: area_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: target_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: alt_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"b\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"bold text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"base\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"document base uri \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: target_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: href_attrs.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"basefont\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"base font size \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: basefont_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"bdo\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"i18n bidi over-ride \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: core_i18n_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: dir_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"big\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"large text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"blockquote\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"long quotation \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: quote_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"body\0" as *const u8 as *const std::ffi::c_char,
                startTag: 1 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"document body \0" as *const u8 as *const std::ffi::c_char,
                subelts: body_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"div\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: body_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: body_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"br\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"forced line break \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: core_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: clear_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"button\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"push button \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: button_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"caption\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table caption \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"center\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"shorthand for div align=center \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"cite\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"citation\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"code\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"computer code fragment\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"col\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table column \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: col_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"colgroup\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table column group \0" as *const u8 as *const std::ffi::c_char,
                subelts: col_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"col\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: col_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"dd\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"definition description \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"del\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"deleted text \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: edit_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"dfn\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"instance definition\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"dir\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"directory list\0" as *const u8 as *const std::ffi::c_char,
                subelts: blockli_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"li\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: compact_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"div\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"generic language/style container\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"dl\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"definition list \0" as *const u8 as *const std::ffi::c_char,
                subelts: dl_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"dd\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: compact_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"dt\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"definition term \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"em\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"emphasis\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"embed\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"generic embedded object \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: embed_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"fieldset\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"form control group \0" as *const u8 as *const std::ffi::c_char,
                subelts: fieldset_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"font\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"local change to font \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: font_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"form\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"interactive form \0" as *const u8 as *const std::ffi::c_char,
                subelts: form_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"fieldset\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: form_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: target_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: action_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"frame\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 2 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"subwindow \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: frame_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"frameset\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 2 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"window subdivision\0" as *const u8 as *const std::ffi::c_char,
                subelts: frameset_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"noframes\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: frameset_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h1\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h2\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h3\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h4\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h5\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"h6\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"heading \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"head\0" as *const u8 as *const std::ffi::c_char,
                startTag: 1 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"document head \0" as *const u8 as *const std::ffi::c_char,
                subelts: head_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: head_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"hr\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"horizontal rule \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: hr_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"html\0" as *const u8 as *const std::ffi::c_char,
                startTag: 1 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"document root element \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_content.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: i18n_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: version_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"i\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"italic text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"iframe\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"inline subwindow \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: iframe_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"img\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"embedded image \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: img_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: src_alt_attrs.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"input\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"form control \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: input_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"ins\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"inserted text\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: edit_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"isindex\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"single line prompt \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: prompt_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"kbd\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"text to be entered by the user\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"label\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"form field label text \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: label_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"legend\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"fieldset legend \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: legend_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"li\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 1 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"list item \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"link\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"a media-independent link \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: link_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: target_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"map\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"client-side image map \0" as *const u8 as *const std::ffi::c_char,
                subelts: map_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: name_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"menu\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"menu list \0" as *const u8 as *const std::ffi::c_char,
                subelts: blockli_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: compact_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"meta\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"generic metainformation \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: meta_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: content_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"noframes\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 2 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"alternate content container for non frame-based rendering \0" as *const u8
                    as *const std::ffi::c_char,
                subelts: noframes_content.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"body\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"noscript\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"alternate content container for non script-based rendering \0" as *const u8
                    as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"div\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"object\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"generic embedded object \0" as *const u8 as *const std::ffi::c_char,
                subelts: object_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"div\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: object_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: object_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"ol\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"ordered list \0" as *const u8 as *const std::ffi::c_char,
                subelts: li_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"li\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: ol_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"optgroup\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"option group \0" as *const u8 as *const std::ffi::c_char,
                subelts: option_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"option\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: optgroup_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: label_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"option\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"selectable choice \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_pcdata.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: option_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"p\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"paragraph \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: align_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"param\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 2 as std::ffi::c_char,
                saveEndTag: 2 as std::ffi::c_char,
                empty: 1 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"named property value \0" as *const u8 as *const std::ffi::c_char,
                subelts: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: param_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: name_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"pre\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"preformatted text \0" as *const u8 as *const std::ffi::c_char,
                subelts: pre_content.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: width_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"q\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"short inline quotation \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: quote_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"s\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"strike-through text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"samp\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"sample program output, scripts, etc.\0" as *const u8
                    as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"script\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 2 as std::ffi::c_char,
                desc: b"script statements \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_pcdata.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: script_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: language_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: type_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"select\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"option selector \0" as *const u8 as *const std::ffi::c_char,
                subelts: select_content.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: select_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"small\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"small text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"span\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"generic language/style container \0" as *const u8
                    as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"strike\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"strike-through text\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"strong\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"strong emphasis\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"style\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"style info \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_pcdata.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: style_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: type_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"sub\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"subscript\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"sup\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"superscript \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"table\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"\0" as *const u8 as *const std::ffi::c_char,
                subelts: table_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"tr\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: table_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: table_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"tbody\0" as *const u8 as *const std::ffi::c_char,
                startTag: 1 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table body \0" as *const u8 as *const std::ffi::c_char,
                subelts: tr_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"tr\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: talign_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"td\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table data cell\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: th_td_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: th_td_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"textarea\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"multi-line text field \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_pcdata.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: textarea_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: rows_cols_attr.as_ptr() as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"tfoot\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table footer \0" as *const u8 as *const std::ffi::c_char,
                subelts: tr_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"tr\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: talign_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"th\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table header cell\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_flow.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: th_td_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: th_td_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"thead\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 1 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table header \0" as *const u8 as *const std::ffi::c_char,
                subelts: tr_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"tr\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: talign_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"title\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"document title \0" as *const u8 as *const std::ffi::c_char,
                subelts: html_pcdata.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: i18n_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"tr\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"table row \0" as *const u8 as *const std::ffi::c_char,
                subelts: tr_contents.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"td\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: talign_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: bgcolor_attr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"tt\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"teletype or monospaced text style\0" as *const u8
                    as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"u\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 3 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 1 as std::ffi::c_char,
                dtd: 1 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"underlined text style\0" as *const u8 as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_depr: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"ul\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 0 as std::ffi::c_char,
                desc: b"unordered list \0" as *const u8 as *const std::ffi::c_char,
                subelts: li_elt.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: b"li\0" as *const u8 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: ul_depr.as_ptr() as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
        {
            let mut init = _htmlElemDesc {
                name: b"var\0" as *const u8 as *const std::ffi::c_char,
                startTag: 0 as std::ffi::c_char,
                endTag: 0 as std::ffi::c_char,
                saveEndTag: 0 as std::ffi::c_char,
                empty: 0 as std::ffi::c_char,
                depr: 0 as std::ffi::c_char,
                dtd: 0 as std::ffi::c_char,
                isinline: 1 as std::ffi::c_char,
                desc: b"instance of a variable or program argument\0" as *const u8
                    as *const std::ffi::c_char,
                subelts: html_inline.as_ptr() as *mut *const std::ffi::c_char,
                defaultsubelt: 0 as *const std::ffi::c_char,
                attrs_opt: html_attrs.as_ptr() as *mut *const std::ffi::c_char,
                attrs_depr: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
                attrs_req: 0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char,
            };
            init
        },
    ]
};
#[c2rust::src_loc = "1052:27"]
static mut htmlStartClose: [*const std::ffi::c_char; 394] = [
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"body\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"link\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"frameset\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"style\0" as *const u8 as *const std::ffi::c_char,
    b"link\0" as *const u8 as *const std::ffi::c_char,
    b"title\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"li\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"li\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"hr\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"dl\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"dt\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"dt\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"dd\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"dd\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"dt\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"dir\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"ol\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"menu\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"ul\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"script\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"table\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"thead\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"tfoot\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"thead\0" as *const u8 as *const std::ffi::c_char,
    b"tbody\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"tbody\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"tr\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"col\0" as *const u8 as *const std::ffi::c_char,
    b"colgroup\0" as *const u8 as *const std::ffi::c_char,
    b"thead\0" as *const u8 as *const std::ffi::c_char,
    b"tfoot\0" as *const u8 as *const std::ffi::c_char,
    b"tbody\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"optgroup\0" as *const u8 as *const std::ffi::c_char,
    b"option\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"option\0" as *const u8 as *const std::ffi::c_char,
    b"option\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"fieldset\0" as *const u8 as *const std::ffi::c_char,
    b"legend\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"listing\0" as *const u8 as *const std::ffi::c_char,
    b"xmp\0" as *const u8 as *const std::ffi::c_char,
    b"a\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"img\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"br\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"map\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"sub\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"sup\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "1154:26"]
static mut htmlNoContentElements: [*const std::ffi::c_char; 3] = [
    b"html\0" as *const u8 as *const std::ffi::c_char,
    b"head\0" as *const u8 as *const std::ffi::c_char,
    0 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "1165:26"]
static mut htmlScriptAttributes: [*const std::ffi::c_char; 18] = [
    b"onclick\0" as *const u8 as *const std::ffi::c_char,
    b"ondblclick\0" as *const u8 as *const std::ffi::c_char,
    b"onmousedown\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseup\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseover\0" as *const u8 as *const std::ffi::c_char,
    b"onmousemove\0" as *const u8 as *const std::ffi::c_char,
    b"onmouseout\0" as *const u8 as *const std::ffi::c_char,
    b"onkeypress\0" as *const u8 as *const std::ffi::c_char,
    b"onkeydown\0" as *const u8 as *const std::ffi::c_char,
    b"onkeyup\0" as *const u8 as *const std::ffi::c_char,
    b"onload\0" as *const u8 as *const std::ffi::c_char,
    b"onunload\0" as *const u8 as *const std::ffi::c_char,
    b"onfocus\0" as *const u8 as *const std::ffi::c_char,
    b"onblur\0" as *const u8 as *const std::ffi::c_char,
    b"onsubmit\0" as *const u8 as *const std::ffi::c_char,
    b"onreset\0" as *const u8 as *const std::ffi::c_char,
    b"onchange\0" as *const u8 as *const std::ffi::c_char,
    b"onselect\0" as *const u8 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "1199:30"]
static mut htmlEndPriority: [elementPriority; 12] = [
    {
        let mut init = elementPriority {
            name: b"div\0" as *const u8 as *const std::ffi::c_char,
            priority: 150 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"td\0" as *const u8 as *const std::ffi::c_char,
            priority: 160 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"th\0" as *const u8 as *const std::ffi::c_char,
            priority: 160 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"tr\0" as *const u8 as *const std::ffi::c_char,
            priority: 170 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"thead\0" as *const u8 as *const std::ffi::c_char,
            priority: 180 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"tbody\0" as *const u8 as *const std::ffi::c_char,
            priority: 180 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"tfoot\0" as *const u8 as *const std::ffi::c_char,
            priority: 180 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"table\0" as *const u8 as *const std::ffi::c_char,
            priority: 190 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"head\0" as *const u8 as *const std::ffi::c_char,
            priority: 200 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"body\0" as *const u8 as *const std::ffi::c_char,
            priority: 200 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: b"html\0" as *const u8 as *const std::ffi::c_char,
            priority: 220 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = elementPriority {
            name: 0 as *const std::ffi::c_char,
            priority: 100 as std::ffi::c_int,
        };
        init
    },
];
#[c2rust::src_loc = "1214:21"]
static mut htmlStartCloseIndex: [*mut *const std::ffi::c_char; 100] =
    [0 as *const *const std::ffi::c_char as *mut *const std::ffi::c_char; 100];
#[c2rust::src_loc = "1215:12"]
static mut htmlStartCloseIndexinitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "1230:1"]
pub unsafe extern "C" fn htmlInitAutoClose() {
    let mut indx: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    if htmlStartCloseIndexinitialized != 0 {
        return;
    }
    indx = 0 as std::ffi::c_int;
    while indx < 100 as std::ffi::c_int {
        htmlStartCloseIndex[indx as usize] = 0 as *mut *const std::ffi::c_char;
        indx += 1;
        indx;
    }
    indx = 0 as std::ffi::c_int;
    while !(htmlStartClose[i as usize]).is_null()
        && indx < 100 as std::ffi::c_int - 1 as std::ffi::c_int
    {
        let fresh4 = indx;
        indx = indx + 1;
        htmlStartCloseIndex[fresh4 as usize] = &*htmlStartClose.as_ptr().offset(i as isize)
            as *const *const std::ffi::c_char
            as *mut *const std::ffi::c_char;
        while !(htmlStartClose[i as usize]).is_null() {
            i += 1;
            i;
        }
        i += 1;
        i;
    }
    htmlStartCloseIndexinitialized = 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1254:1"]
pub unsafe extern "C" fn htmlTagLookup(mut tag: *const xmlChar) -> *const htmlElemDesc {
    let mut i: std::ffi::c_uint = 0;
    i = 0 as std::ffi::c_uint;
    while (i as std::ffi::c_ulong)
        < (::core::mem::size_of::<[htmlElemDesc; 92]>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<htmlElemDesc>() as std::ffi::c_ulong)
    {
        if xmlStrcasecmp(tag, html40ElementTable[i as usize].name as *mut xmlChar) == 0 {
            return &*html40ElementTable.as_ptr().offset(i as isize) as *const htmlElemDesc
                as htmlElemDescPtr as *const htmlElemDesc;
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as *const htmlElemDesc;
}
#[c2rust::src_loc = "1272:1"]
unsafe extern "C" fn htmlGetEndPriority(mut name: *const xmlChar) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    while !(htmlEndPriority[i as usize].name).is_null()
        && xmlStrEqual(htmlEndPriority[i as usize].name as *const xmlChar, name) == 0
    {
        i += 1;
        i;
    }
    return htmlEndPriority[i as usize].priority;
}
#[c2rust::src_loc = "1295:1"]
unsafe extern "C" fn htmlCheckAutoClose(
    mut newtag: *const xmlChar,
    mut oldtag: *const xmlChar,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut indx: std::ffi::c_int = 0;
    let mut closed: *mut *const std::ffi::c_char = 0 as *mut *const std::ffi::c_char;
    if htmlStartCloseIndexinitialized == 0 as std::ffi::c_int {
        htmlInitAutoClose();
    }
    indx = 0 as std::ffi::c_int;
    while indx < 100 as std::ffi::c_int {
        closed = htmlStartCloseIndex[indx as usize];
        if closed.is_null() {
            return 0 as std::ffi::c_int;
        }
        if xmlStrEqual(*closed as *mut xmlChar, newtag) != 0 {
            break;
        }
        indx += 1;
        indx;
    }
    i = closed.offset_from(htmlStartClose.as_ptr()) as std::ffi::c_long as std::ffi::c_int;
    i += 1;
    i;
    while !(htmlStartClose[i as usize]).is_null() {
        if xmlStrEqual(htmlStartClose[i as usize] as *mut xmlChar, oldtag) != 0 {
            return 1 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1332:1"]
unsafe extern "C" fn htmlAutoCloseOnClose(mut ctxt: htmlParserCtxtPtr, mut newtag: *const xmlChar) {
    let mut info: *const htmlElemDesc = 0 as *const htmlElemDesc;
    let mut i: std::ffi::c_int = 0;
    let mut priority: std::ffi::c_int = 0;
    priority = htmlGetEndPriority(newtag);
    i = (*ctxt).nameNr - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        if xmlStrEqual(newtag, *((*ctxt).nameTab).offset(i as isize)) != 0 {
            break;
        }
        if htmlGetEndPriority(*((*ctxt).nameTab).offset(i as isize)) > priority {
            return;
        }
        i -= 1;
        i;
    }
    if i < 0 as std::ffi::c_int {
        return;
    }
    while xmlStrEqual(newtag, (*ctxt).name) == 0 {
        info = htmlTagLookup((*ctxt).name);
        if !info.is_null() && (*info).endTag as std::ffi::c_int == 3 as std::ffi::c_int {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_TAG_NAME_MISMATCH,
                b"Opening and ending tag mismatch: %s and %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                newtag,
                (*ctxt).name,
            );
        }
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ctxt).name,
            );
        }
        htmlnamePop(ctxt);
    }
}
#[c2rust::src_loc = "1375:1"]
unsafe extern "C" fn htmlAutoCloseOnEnd(mut ctxt: htmlParserCtxtPtr) {
    let mut i: std::ffi::c_int = 0;
    if (*ctxt).nameNr == 0 as std::ffi::c_int {
        return;
    }
    i = (*ctxt).nameNr - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ctxt).name,
            );
        }
        htmlnamePop(ctxt);
        i -= 1;
        i;
    }
}
#[c2rust::src_loc = "1401:1"]
unsafe extern "C" fn htmlAutoClose(mut ctxt: htmlParserCtxtPtr, mut newtag: *const xmlChar) {
    while !newtag.is_null()
        && !((*ctxt).name).is_null()
        && htmlCheckAutoClose(newtag, (*ctxt).name) != 0
    {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ctxt).name,
            );
        }
        htmlnamePop(ctxt);
    }
    if newtag.is_null() {
        htmlAutoCloseOnEnd(ctxt);
        return;
    }
    while newtag.is_null()
        && !((*ctxt).name).is_null()
        && (xmlStrEqual(
            (*ctxt).name,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
            || xmlStrEqual(
                (*ctxt).name,
                b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                (*ctxt).name,
                b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0)
    {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                (*ctxt).userData,
                (*ctxt).name,
            );
        }
        htmlnamePop(ctxt);
    }
}
#[no_mangle]
#[c2rust::src_loc = "1437:1"]
pub unsafe extern "C" fn htmlAutoCloseTag(
    mut doc: htmlDocPtr,
    mut name: *const xmlChar,
    mut elem: htmlNodePtr,
) -> std::ffi::c_int {
    let mut child: htmlNodePtr = 0 as *mut xmlNode;
    if elem.is_null() {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(name, (*elem).name) != 0 {
        return 0 as std::ffi::c_int;
    }
    if htmlCheckAutoClose((*elem).name, name) != 0 {
        return 1 as std::ffi::c_int;
    }
    child = (*elem).children as htmlNodePtr;
    while !child.is_null() {
        if htmlAutoCloseTag(doc, name, child) != 0 {
            return 1 as std::ffi::c_int;
        }
        child = (*child).next as htmlNodePtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1463:1"]
pub unsafe extern "C" fn htmlIsAutoClosed(
    mut doc: htmlDocPtr,
    mut elem: htmlNodePtr,
) -> std::ffi::c_int {
    let mut child: htmlNodePtr = 0 as *mut xmlNode;
    if elem.is_null() {
        return 1 as std::ffi::c_int;
    }
    child = (*elem).children as htmlNodePtr;
    while !child.is_null() {
        if htmlAutoCloseTag(doc, (*elem).name, child) != 0 {
            return 1 as std::ffi::c_int;
        }
        child = (*child).next as htmlNodePtr;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1485:1"]
unsafe extern "C" fn htmlCheckImplied(mut ctxt: htmlParserCtxtPtr, mut newtag: *const xmlChar) {
    let mut i: std::ffi::c_int = 0;
    if (*ctxt).options & HTML_PARSE_NOIMPLIED as std::ffi::c_int != 0 {
        return;
    }
    if htmlOmittedDefaultValue == 0 {
        return;
    }
    if xmlStrEqual(
        newtag,
        b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return;
    }
    if (*ctxt).nameNr <= 0 as std::ffi::c_int {
        htmlnamePush(
            ctxt,
            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                0 as *mut *const xmlChar,
            );
        }
    }
    if xmlStrEqual(
        newtag,
        b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
        || xmlStrEqual(
            newtag,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        return;
    }
    if (*ctxt).nameNr <= 1 as std::ffi::c_int
        && (xmlStrEqual(
            newtag,
            b"script\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
            || xmlStrEqual(
                newtag,
                b"style\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                newtag,
                b"meta\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                newtag,
                b"link\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                newtag,
                b"title\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                newtag,
                b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0)
    {
        if (*ctxt).html >= 3 as std::ffi::c_int {
            return;
        }
        htmlnamePush(
            ctxt,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                0 as *mut *const xmlChar,
            );
        }
    } else if xmlStrEqual(
        newtag,
        b"noframes\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) == 0
        && xmlStrEqual(
            newtag,
            b"frame\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
        && xmlStrEqual(
            newtag,
            b"frameset\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
    {
        if (*ctxt).html >= 10 as std::ffi::c_int {
            return;
        }
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).nameNr {
            if xmlStrEqual(
                *((*ctxt).nameTab).offset(i as isize),
                b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return;
            }
            if xmlStrEqual(
                *((*ctxt).nameTab).offset(i as isize),
                b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return;
            }
            i += 1;
            i;
        }
        htmlnamePush(
            ctxt,
            b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                0 as *mut *const xmlChar,
            );
        }
    }
}
#[c2rust::src_loc = "1553:1"]
unsafe extern "C" fn htmlCheckParagraph(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut tag: *const xmlChar = 0 as *const xmlChar;
    let mut i: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    tag = (*ctxt).name;
    if tag.is_null() {
        htmlAutoClose(
            ctxt,
            b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        htmlCheckImplied(
            ctxt,
            b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        htmlnamePush(
            ctxt,
            b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
            ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                (*ctxt).userData,
                b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                0 as *mut *const xmlChar,
            );
        }
        return 1 as std::ffi::c_int;
    }
    if htmlOmittedDefaultValue == 0 {
        return 0 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_int;
    while !(htmlNoContentElements[i as usize]).is_null() {
        if xmlStrEqual(tag, htmlNoContentElements[i as usize] as *mut xmlChar) != 0 {
            htmlAutoClose(
                ctxt,
                b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            htmlCheckImplied(
                ctxt,
                b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            htmlnamePush(
                ctxt,
                b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
                ((*(*ctxt).sax).startElement).expect("non-null function pointer")(
                    (*ctxt).userData,
                    b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    0 as *mut *const xmlChar,
                );
            }
            return 1 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1592:1"]
pub unsafe extern "C" fn htmlIsScriptAttribute(mut name: *const xmlChar) -> std::ffi::c_int {
    let mut i: std::ffi::c_uint = 0;
    if name.is_null() {
        return 0 as std::ffi::c_int;
    }
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 'o' as i32
        || *name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != 'n' as i32
    {
        return 0 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_uint;
    while (i as std::ffi::c_ulong)
        < (::core::mem::size_of::<[*const std::ffi::c_char; 18]>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as std::ffi::c_ulong)
    {
        if xmlStrEqual(name, htmlScriptAttributes[i as usize] as *const xmlChar) != 0 {
            return 1 as std::ffi::c_int;
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1619:30"]
static mut html40EntitiesTable: [htmlEntityDesc; 253] = [
    {
        let mut init = _htmlEntityDesc {
            value: 34 as std::ffi::c_uint,
            name: b"quot\0" as *const u8 as *const std::ffi::c_char,
            desc: b"quotation mark = APL quote, U+0022 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 38 as std::ffi::c_uint,
            name: b"amp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"ampersand, U+0026 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 39 as std::ffi::c_uint,
            name: b"apos\0" as *const u8 as *const std::ffi::c_char,
            desc: b"single quote\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 60 as std::ffi::c_uint,
            name: b"lt\0" as *const u8 as *const std::ffi::c_char,
            desc: b"less-than sign, U+003C ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 62 as std::ffi::c_uint,
            name: b"gt\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greater-than sign, U+003E ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 160 as std::ffi::c_uint,
            name: b"nbsp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"no-break space = non-breaking space, U+00A0 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 161 as std::ffi::c_uint,
            name: b"iexcl\0" as *const u8 as *const std::ffi::c_char,
            desc: b"inverted exclamation mark, U+00A1 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 162 as std::ffi::c_uint,
            name: b"cent\0" as *const u8 as *const std::ffi::c_char,
            desc: b"cent sign, U+00A2 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 163 as std::ffi::c_uint,
            name: b"pound\0" as *const u8 as *const std::ffi::c_char,
            desc: b"pound sign, U+00A3 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 164 as std::ffi::c_uint,
            name: b"curren\0" as *const u8 as *const std::ffi::c_char,
            desc: b"currency sign, U+00A4 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 165 as std::ffi::c_uint,
            name: b"yen\0" as *const u8 as *const std::ffi::c_char,
            desc: b"yen sign = yuan sign, U+00A5 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 166 as std::ffi::c_uint,
            name: b"brvbar\0" as *const u8 as *const std::ffi::c_char,
            desc: b"broken bar = broken vertical bar, U+00A6 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 167 as std::ffi::c_uint,
            name: b"sect\0" as *const u8 as *const std::ffi::c_char,
            desc: b"section sign, U+00A7 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 168 as std::ffi::c_uint,
            name: b"uml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"diaeresis = spacing diaeresis, U+00A8 ISOdia\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 169 as std::ffi::c_uint,
            name: b"copy\0" as *const u8 as *const std::ffi::c_char,
            desc: b"copyright sign, U+00A9 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 170 as std::ffi::c_uint,
            name: b"ordf\0" as *const u8 as *const std::ffi::c_char,
            desc: b"feminine ordinal indicator, U+00AA ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 171 as std::ffi::c_uint,
            name: b"laquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left-pointing double angle quotation mark = left pointing guillemet, U+00AB ISOnum\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 172 as std::ffi::c_uint,
            name: b"not\0" as *const u8 as *const std::ffi::c_char,
            desc: b"not sign, U+00AC ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 173 as std::ffi::c_uint,
            name: b"shy\0" as *const u8 as *const std::ffi::c_char,
            desc: b"soft hyphen = discretionary hyphen, U+00AD ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 174 as std::ffi::c_uint,
            name: b"reg\0" as *const u8 as *const std::ffi::c_char,
            desc: b"registered sign = registered trade mark sign, U+00AE ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 175 as std::ffi::c_uint,
            name: b"macr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"macron = spacing macron = overline = APL overbar, U+00AF ISOdia\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 176 as std::ffi::c_uint,
            name: b"deg\0" as *const u8 as *const std::ffi::c_char,
            desc: b"degree sign, U+00B0 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 177 as std::ffi::c_uint,
            name: b"plusmn\0" as *const u8 as *const std::ffi::c_char,
            desc: b"plus-minus sign = plus-or-minus sign, U+00B1 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 178 as std::ffi::c_uint,
            name: b"sup2\0" as *const u8 as *const std::ffi::c_char,
            desc: b"superscript two = superscript digit two = squared, U+00B2 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 179 as std::ffi::c_uint,
            name: b"sup3\0" as *const u8 as *const std::ffi::c_char,
            desc: b"superscript three = superscript digit three = cubed, U+00B3 ISOnum\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 180 as std::ffi::c_uint,
            name: b"acute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"acute accent = spacing acute, U+00B4 ISOdia\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 181 as std::ffi::c_uint,
            name: b"micro\0" as *const u8 as *const std::ffi::c_char,
            desc: b"micro sign, U+00B5 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 182 as std::ffi::c_uint,
            name: b"para\0" as *const u8 as *const std::ffi::c_char,
            desc: b"pilcrow sign = paragraph sign, U+00B6 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 183 as std::ffi::c_uint,
            name: b"middot\0" as *const u8 as *const std::ffi::c_char,
            desc: b"middle dot = Georgian comma Greek middle dot, U+00B7 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 184 as std::ffi::c_uint,
            name: b"cedil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"cedilla = spacing cedilla, U+00B8 ISOdia\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 185 as std::ffi::c_uint,
            name: b"sup1\0" as *const u8 as *const std::ffi::c_char,
            desc: b"superscript one = superscript digit one, U+00B9 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 186 as std::ffi::c_uint,
            name: b"ordm\0" as *const u8 as *const std::ffi::c_char,
            desc: b"masculine ordinal indicator, U+00BA ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 187 as std::ffi::c_uint,
            name: b"raquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right-pointing double angle quotation mark right pointing guillemet, U+00BB ISOnum\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 188 as std::ffi::c_uint,
            name: b"frac14\0" as *const u8 as *const std::ffi::c_char,
            desc: b"vulgar fraction one quarter = fraction one quarter, U+00BC ISOnum\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 189 as std::ffi::c_uint,
            name: b"frac12\0" as *const u8 as *const std::ffi::c_char,
            desc: b"vulgar fraction one half = fraction one half, U+00BD ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 190 as std::ffi::c_uint,
            name: b"frac34\0" as *const u8 as *const std::ffi::c_char,
            desc: b"vulgar fraction three quarters = fraction three quarters, U+00BE ISOnum\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 191 as std::ffi::c_uint,
            name: b"iquest\0" as *const u8 as *const std::ffi::c_char,
            desc: b"inverted question mark = turned question mark, U+00BF ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 192 as std::ffi::c_uint,
            name: b"Agrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with grave = latin capital letter A grave, U+00C0 ISOlat1\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 193 as std::ffi::c_uint,
            name: b"Aacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with acute, U+00C1 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 194 as std::ffi::c_uint,
            name: b"Acirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with circumflex, U+00C2 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 195 as std::ffi::c_uint,
            name: b"Atilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with tilde, U+00C3 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 196 as std::ffi::c_uint,
            name: b"Auml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with diaeresis, U+00C4 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 197 as std::ffi::c_uint,
            name: b"Aring\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter A with ring above = latin capital letter A ring, U+00C5 ISOlat1\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 198 as std::ffi::c_uint,
            name: b"AElig\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter AE = latin capital ligature AE, U+00C6 ISOlat1\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 199 as std::ffi::c_uint,
            name: b"Ccedil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter C with cedilla, U+00C7 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 200 as std::ffi::c_uint,
            name: b"Egrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter E with grave, U+00C8 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 201 as std::ffi::c_uint,
            name: b"Eacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter E with acute, U+00C9 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 202 as std::ffi::c_uint,
            name: b"Ecirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter E with circumflex, U+00CA ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 203 as std::ffi::c_uint,
            name: b"Euml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter E with diaeresis, U+00CB ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 204 as std::ffi::c_uint,
            name: b"Igrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter I with grave, U+00CC ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 205 as std::ffi::c_uint,
            name: b"Iacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter I with acute, U+00CD ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 206 as std::ffi::c_uint,
            name: b"Icirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter I with circumflex, U+00CE ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 207 as std::ffi::c_uint,
            name: b"Iuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter I with diaeresis, U+00CF ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 208 as std::ffi::c_uint,
            name: b"ETH\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter ETH, U+00D0 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 209 as std::ffi::c_uint,
            name: b"Ntilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter N with tilde, U+00D1 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 210 as std::ffi::c_uint,
            name: b"Ograve\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter O with grave, U+00D2 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 211 as std::ffi::c_uint,
            name: b"Oacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter O with acute, U+00D3 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 212 as std::ffi::c_uint,
            name: b"Ocirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter O with circumflex, U+00D4 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 213 as std::ffi::c_uint,
            name: b"Otilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter O with tilde, U+00D5 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 214 as std::ffi::c_uint,
            name: b"Ouml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter O with diaeresis, U+00D6 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 215 as std::ffi::c_uint,
            name: b"times\0" as *const u8 as *const std::ffi::c_char,
            desc: b"multiplication sign, U+00D7 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 216 as std::ffi::c_uint,
            name: b"Oslash\0" as *const u8 as *const std::ffi::c_char,
            desc:
                b"latin capital letter O with stroke latin capital letter O slash, U+00D8 ISOlat1\0"
                    as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 217 as std::ffi::c_uint,
            name: b"Ugrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter U with grave, U+00D9 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 218 as std::ffi::c_uint,
            name: b"Uacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter U with acute, U+00DA ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 219 as std::ffi::c_uint,
            name: b"Ucirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter U with circumflex, U+00DB ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 220 as std::ffi::c_uint,
            name: b"Uuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter U with diaeresis, U+00DC ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 221 as std::ffi::c_uint,
            name: b"Yacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter Y with acute, U+00DD ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 222 as std::ffi::c_uint,
            name: b"THORN\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter THORN, U+00DE ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 223 as std::ffi::c_uint,
            name: b"szlig\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter sharp s = ess-zed, U+00DF ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 224 as std::ffi::c_uint,
            name: b"agrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with grave = latin small letter a grave, U+00E0 ISOlat1\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 225 as std::ffi::c_uint,
            name: b"aacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with acute, U+00E1 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 226 as std::ffi::c_uint,
            name: b"acirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with circumflex, U+00E2 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 227 as std::ffi::c_uint,
            name: b"atilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with tilde, U+00E3 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 228 as std::ffi::c_uint,
            name: b"auml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with diaeresis, U+00E4 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 229 as std::ffi::c_uint,
            name: b"aring\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter a with ring above = latin small letter a ring, U+00E5 ISOlat1\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 230 as std::ffi::c_uint,
            name: b"aelig\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter ae = latin small ligature ae, U+00E6 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 231 as std::ffi::c_uint,
            name: b"ccedil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter c with cedilla, U+00E7 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 232 as std::ffi::c_uint,
            name: b"egrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter e with grave, U+00E8 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 233 as std::ffi::c_uint,
            name: b"eacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter e with acute, U+00E9 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 234 as std::ffi::c_uint,
            name: b"ecirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter e with circumflex, U+00EA ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 235 as std::ffi::c_uint,
            name: b"euml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter e with diaeresis, U+00EB ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 236 as std::ffi::c_uint,
            name: b"igrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter i with grave, U+00EC ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 237 as std::ffi::c_uint,
            name: b"iacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter i with acute, U+00ED ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 238 as std::ffi::c_uint,
            name: b"icirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter i with circumflex, U+00EE ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 239 as std::ffi::c_uint,
            name: b"iuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter i with diaeresis, U+00EF ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 240 as std::ffi::c_uint,
            name: b"eth\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter eth, U+00F0 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 241 as std::ffi::c_uint,
            name: b"ntilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter n with tilde, U+00F1 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 242 as std::ffi::c_uint,
            name: b"ograve\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter o with grave, U+00F2 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 243 as std::ffi::c_uint,
            name: b"oacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter o with acute, U+00F3 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 244 as std::ffi::c_uint,
            name: b"ocirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter o with circumflex, U+00F4 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 245 as std::ffi::c_uint,
            name: b"otilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter o with tilde, U+00F5 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 246 as std::ffi::c_uint,
            name: b"ouml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter o with diaeresis, U+00F6 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 247 as std::ffi::c_uint,
            name: b"divide\0" as *const u8 as *const std::ffi::c_char,
            desc: b"division sign, U+00F7 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 248 as std::ffi::c_uint,
            name: b"oslash\0" as *const u8 as *const std::ffi::c_char,
            desc:
                b"latin small letter o with stroke, = latin small letter o slash, U+00F8 ISOlat1\0"
                    as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 249 as std::ffi::c_uint,
            name: b"ugrave\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter u with grave, U+00F9 ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 250 as std::ffi::c_uint,
            name: b"uacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter u with acute, U+00FA ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 251 as std::ffi::c_uint,
            name: b"ucirc\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter u with circumflex, U+00FB ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 252 as std::ffi::c_uint,
            name: b"uuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter u with diaeresis, U+00FC ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 253 as std::ffi::c_uint,
            name: b"yacute\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter y with acute, U+00FD ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 254 as std::ffi::c_uint,
            name: b"thorn\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter thorn with, U+00FE ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 255 as std::ffi::c_uint,
            name: b"yuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter y with diaeresis, U+00FF ISOlat1\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 338 as std::ffi::c_uint,
            name: b"OElig\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital ligature OE, U+0152 ISOlat2\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 339 as std::ffi::c_uint,
            name: b"oelig\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small ligature oe, U+0153 ISOlat2\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 352 as std::ffi::c_uint,
            name: b"Scaron\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter S with caron, U+0160 ISOlat2\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 353 as std::ffi::c_uint,
            name: b"scaron\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small letter s with caron, U+0161 ISOlat2\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 376 as std::ffi::c_uint,
            name: b"Yuml\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin capital letter Y with diaeresis, U+0178 ISOlat2\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 402 as std::ffi::c_uint,
            name: b"fnof\0" as *const u8 as *const std::ffi::c_char,
            desc: b"latin small f with hook = function = florin, U+0192 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 710 as std::ffi::c_uint,
            name: b"circ\0" as *const u8 as *const std::ffi::c_char,
            desc: b"modifier letter circumflex accent, U+02C6 ISOpub\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 732 as std::ffi::c_uint,
            name: b"tilde\0" as *const u8 as *const std::ffi::c_char,
            desc: b"small tilde, U+02DC ISOdia\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 913 as std::ffi::c_uint,
            name: b"Alpha\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter alpha, U+0391\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 914 as std::ffi::c_uint,
            name: b"Beta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter beta, U+0392\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 915 as std::ffi::c_uint,
            name: b"Gamma\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter gamma, U+0393 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 916 as std::ffi::c_uint,
            name: b"Delta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter delta, U+0394 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 917 as std::ffi::c_uint,
            name: b"Epsilon\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter epsilon, U+0395\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 918 as std::ffi::c_uint,
            name: b"Zeta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter zeta, U+0396\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 919 as std::ffi::c_uint,
            name: b"Eta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter eta, U+0397\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 920 as std::ffi::c_uint,
            name: b"Theta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter theta, U+0398 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 921 as std::ffi::c_uint,
            name: b"Iota\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter iota, U+0399\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 922 as std::ffi::c_uint,
            name: b"Kappa\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter kappa, U+039A\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 923 as std::ffi::c_uint,
            name: b"Lambda\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter lambda, U+039B ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 924 as std::ffi::c_uint,
            name: b"Mu\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter mu, U+039C\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 925 as std::ffi::c_uint,
            name: b"Nu\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter nu, U+039D\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 926 as std::ffi::c_uint,
            name: b"Xi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter xi, U+039E ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 927 as std::ffi::c_uint,
            name: b"Omicron\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter omicron, U+039F\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 928 as std::ffi::c_uint,
            name: b"Pi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter pi, U+03A0 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 929 as std::ffi::c_uint,
            name: b"Rho\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter rho, U+03A1\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 931 as std::ffi::c_uint,
            name: b"Sigma\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter sigma, U+03A3 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 932 as std::ffi::c_uint,
            name: b"Tau\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter tau, U+03A4\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 933 as std::ffi::c_uint,
            name: b"Upsilon\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter upsilon, U+03A5 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 934 as std::ffi::c_uint,
            name: b"Phi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter phi, U+03A6 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 935 as std::ffi::c_uint,
            name: b"Chi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter chi, U+03A7\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 936 as std::ffi::c_uint,
            name: b"Psi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter psi, U+03A8 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 937 as std::ffi::c_uint,
            name: b"Omega\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek capital letter omega, U+03A9 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 945 as std::ffi::c_uint,
            name: b"alpha\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter alpha, U+03B1 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 946 as std::ffi::c_uint,
            name: b"beta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter beta, U+03B2 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 947 as std::ffi::c_uint,
            name: b"gamma\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter gamma, U+03B3 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 948 as std::ffi::c_uint,
            name: b"delta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter delta, U+03B4 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 949 as std::ffi::c_uint,
            name: b"epsilon\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter epsilon, U+03B5 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 950 as std::ffi::c_uint,
            name: b"zeta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter zeta, U+03B6 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 951 as std::ffi::c_uint,
            name: b"eta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter eta, U+03B7 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 952 as std::ffi::c_uint,
            name: b"theta\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter theta, U+03B8 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 953 as std::ffi::c_uint,
            name: b"iota\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter iota, U+03B9 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 954 as std::ffi::c_uint,
            name: b"kappa\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter kappa, U+03BA ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 955 as std::ffi::c_uint,
            name: b"lambda\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter lambda, U+03BB ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 956 as std::ffi::c_uint,
            name: b"mu\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter mu, U+03BC ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 957 as std::ffi::c_uint,
            name: b"nu\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter nu, U+03BD ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 958 as std::ffi::c_uint,
            name: b"xi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter xi, U+03BE ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 959 as std::ffi::c_uint,
            name: b"omicron\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter omicron, U+03BF NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 960 as std::ffi::c_uint,
            name: b"pi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter pi, U+03C0 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 961 as std::ffi::c_uint,
            name: b"rho\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter rho, U+03C1 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 962 as std::ffi::c_uint,
            name: b"sigmaf\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter final sigma, U+03C2 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 963 as std::ffi::c_uint,
            name: b"sigma\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter sigma, U+03C3 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 964 as std::ffi::c_uint,
            name: b"tau\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter tau, U+03C4 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 965 as std::ffi::c_uint,
            name: b"upsilon\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter upsilon, U+03C5 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 966 as std::ffi::c_uint,
            name: b"phi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter phi, U+03C6 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 967 as std::ffi::c_uint,
            name: b"chi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter chi, U+03C7 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 968 as std::ffi::c_uint,
            name: b"psi\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter psi, U+03C8 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 969 as std::ffi::c_uint,
            name: b"omega\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter omega, U+03C9 ISOgrk3\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 977 as std::ffi::c_uint,
            name: b"thetasym\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek small letter theta symbol, U+03D1 NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 978 as std::ffi::c_uint,
            name: b"upsih\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek upsilon with hook symbol, U+03D2 NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 982 as std::ffi::c_uint,
            name: b"piv\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greek pi symbol, U+03D6 ISOgrk3\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8194 as std::ffi::c_uint,
            name: b"ensp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"en space, U+2002 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8195 as std::ffi::c_uint,
            name: b"emsp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"em space, U+2003 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8201 as std::ffi::c_uint,
            name: b"thinsp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"thin space, U+2009 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8204 as std::ffi::c_uint,
            name: b"zwnj\0" as *const u8 as *const std::ffi::c_char,
            desc: b"zero width non-joiner, U+200C NEW RFC 2070\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8205 as std::ffi::c_uint,
            name: b"zwj\0" as *const u8 as *const std::ffi::c_char,
            desc: b"zero width joiner, U+200D NEW RFC 2070\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8206 as std::ffi::c_uint,
            name: b"lrm\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left-to-right mark, U+200E NEW RFC 2070\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8207 as std::ffi::c_uint,
            name: b"rlm\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right-to-left mark, U+200F NEW RFC 2070\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8211 as std::ffi::c_uint,
            name: b"ndash\0" as *const u8 as *const std::ffi::c_char,
            desc: b"en dash, U+2013 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8212 as std::ffi::c_uint,
            name: b"mdash\0" as *const u8 as *const std::ffi::c_char,
            desc: b"em dash, U+2014 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8216 as std::ffi::c_uint,
            name: b"lsquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left single quotation mark, U+2018 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8217 as std::ffi::c_uint,
            name: b"rsquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right single quotation mark, U+2019 ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8218 as std::ffi::c_uint,
            name: b"sbquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"single low-9 quotation mark, U+201A NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8220 as std::ffi::c_uint,
            name: b"ldquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left double quotation mark, U+201C ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8221 as std::ffi::c_uint,
            name: b"rdquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right double quotation mark, U+201D ISOnum\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8222 as std::ffi::c_uint,
            name: b"bdquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"double low-9 quotation mark, U+201E NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8224 as std::ffi::c_uint,
            name: b"dagger\0" as *const u8 as *const std::ffi::c_char,
            desc: b"dagger, U+2020 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8225 as std::ffi::c_uint,
            name: b"Dagger\0" as *const u8 as *const std::ffi::c_char,
            desc: b"double dagger, U+2021 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8226 as std::ffi::c_uint,
            name: b"bull\0" as *const u8 as *const std::ffi::c_char,
            desc: b"bullet = black small circle, U+2022 ISOpub\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8230 as std::ffi::c_uint,
            name: b"hellip\0" as *const u8 as *const std::ffi::c_char,
            desc: b"horizontal ellipsis = three dot leader, U+2026 ISOpub\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8240 as std::ffi::c_uint,
            name: b"permil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"per mille sign, U+2030 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8242 as std::ffi::c_uint,
            name: b"prime\0" as *const u8 as *const std::ffi::c_char,
            desc: b"prime = minutes = feet, U+2032 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8243 as std::ffi::c_uint,
            name: b"Prime\0" as *const u8 as *const std::ffi::c_char,
            desc: b"double prime = seconds = inches, U+2033 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8249 as std::ffi::c_uint,
            name: b"lsaquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"single left-pointing angle quotation mark, U+2039 ISO proposed\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8250 as std::ffi::c_uint,
            name: b"rsaquo\0" as *const u8 as *const std::ffi::c_char,
            desc: b"single right-pointing angle quotation mark, U+203A ISO proposed\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8254 as std::ffi::c_uint,
            name: b"oline\0" as *const u8 as *const std::ffi::c_char,
            desc: b"overline = spacing overscore, U+203E NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8260 as std::ffi::c_uint,
            name: b"frasl\0" as *const u8 as *const std::ffi::c_char,
            desc: b"fraction slash, U+2044 NEW\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8364 as std::ffi::c_uint,
            name: b"euro\0" as *const u8 as *const std::ffi::c_char,
            desc: b"euro sign, U+20AC NEW\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8465 as std::ffi::c_uint,
            name: b"image\0" as *const u8 as *const std::ffi::c_char,
            desc: b"blackletter capital I = imaginary part, U+2111 ISOamso\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8472 as std::ffi::c_uint,
            name: b"weierp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"script capital P = power set = Weierstrass p, U+2118 ISOamso\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8476 as std::ffi::c_uint,
            name: b"real\0" as *const u8 as *const std::ffi::c_char,
            desc: b"blackletter capital R = real part symbol, U+211C ISOamso\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8482 as std::ffi::c_uint,
            name: b"trade\0" as *const u8 as *const std::ffi::c_char,
            desc: b"trade mark sign, U+2122 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8501 as std::ffi::c_uint,
            name: b"alefsym\0" as *const u8 as *const std::ffi::c_char,
            desc: b"alef symbol = first transfinite cardinal, U+2135 NEW\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8592 as std::ffi::c_uint,
            name: b"larr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"leftwards arrow, U+2190 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8593 as std::ffi::c_uint,
            name: b"uarr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"upwards arrow, U+2191 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8594 as std::ffi::c_uint,
            name: b"rarr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"rightwards arrow, U+2192 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8595 as std::ffi::c_uint,
            name: b"darr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"downwards arrow, U+2193 ISOnum\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8596 as std::ffi::c_uint,
            name: b"harr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left right arrow, U+2194 ISOamsa\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8629 as std::ffi::c_uint,
            name: b"crarr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"downwards arrow with corner leftwards = carriage return, U+21B5 NEW\0"
                as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8656 as std::ffi::c_uint,
            name: b"lArr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"leftwards double arrow, U+21D0 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8657 as std::ffi::c_uint,
            name: b"uArr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"upwards double arrow, U+21D1 ISOamsa\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8658 as std::ffi::c_uint,
            name: b"rArr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"rightwards double arrow, U+21D2 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8659 as std::ffi::c_uint,
            name: b"dArr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"downwards double arrow, U+21D3 ISOamsa\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8660 as std::ffi::c_uint,
            name: b"hArr\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left right double arrow, U+21D4 ISOamsa\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8704 as std::ffi::c_uint,
            name: b"forall\0" as *const u8 as *const std::ffi::c_char,
            desc: b"for all, U+2200 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8706 as std::ffi::c_uint,
            name: b"part\0" as *const u8 as *const std::ffi::c_char,
            desc: b"partial differential, U+2202 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8707 as std::ffi::c_uint,
            name: b"exist\0" as *const u8 as *const std::ffi::c_char,
            desc: b"there exists, U+2203 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8709 as std::ffi::c_uint,
            name: b"empty\0" as *const u8 as *const std::ffi::c_char,
            desc: b"empty set = null set = diameter, U+2205 ISOamso\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8711 as std::ffi::c_uint,
            name: b"nabla\0" as *const u8 as *const std::ffi::c_char,
            desc: b"nabla = backward difference, U+2207 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8712 as std::ffi::c_uint,
            name: b"isin\0" as *const u8 as *const std::ffi::c_char,
            desc: b"element of, U+2208 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8713 as std::ffi::c_uint,
            name: b"notin\0" as *const u8 as *const std::ffi::c_char,
            desc: b"not an element of, U+2209 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8715 as std::ffi::c_uint,
            name: b"ni\0" as *const u8 as *const std::ffi::c_char,
            desc: b"contains as member, U+220B ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8719 as std::ffi::c_uint,
            name: b"prod\0" as *const u8 as *const std::ffi::c_char,
            desc: b"n-ary product = product sign, U+220F ISOamsb\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8721 as std::ffi::c_uint,
            name: b"sum\0" as *const u8 as *const std::ffi::c_char,
            desc: b"n-ary summation, U+2211 ISOamsb\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8722 as std::ffi::c_uint,
            name: b"minus\0" as *const u8 as *const std::ffi::c_char,
            desc: b"minus sign, U+2212 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8727 as std::ffi::c_uint,
            name: b"lowast\0" as *const u8 as *const std::ffi::c_char,
            desc: b"asterisk operator, U+2217 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8730 as std::ffi::c_uint,
            name: b"radic\0" as *const u8 as *const std::ffi::c_char,
            desc: b"square root = radical sign, U+221A ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8733 as std::ffi::c_uint,
            name: b"prop\0" as *const u8 as *const std::ffi::c_char,
            desc: b"proportional to, U+221D ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8734 as std::ffi::c_uint,
            name: b"infin\0" as *const u8 as *const std::ffi::c_char,
            desc: b"infinity, U+221E ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8736 as std::ffi::c_uint,
            name: b"ang\0" as *const u8 as *const std::ffi::c_char,
            desc: b"angle, U+2220 ISOamso\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8743 as std::ffi::c_uint,
            name: b"and\0" as *const u8 as *const std::ffi::c_char,
            desc: b"logical and = wedge, U+2227 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8744 as std::ffi::c_uint,
            name: b"or\0" as *const u8 as *const std::ffi::c_char,
            desc: b"logical or = vee, U+2228 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8745 as std::ffi::c_uint,
            name: b"cap\0" as *const u8 as *const std::ffi::c_char,
            desc: b"intersection = cap, U+2229 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8746 as std::ffi::c_uint,
            name: b"cup\0" as *const u8 as *const std::ffi::c_char,
            desc: b"union = cup, U+222A ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8747 as std::ffi::c_uint,
            name: b"int\0" as *const u8 as *const std::ffi::c_char,
            desc: b"integral, U+222B ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8756 as std::ffi::c_uint,
            name: b"there4\0" as *const u8 as *const std::ffi::c_char,
            desc: b"therefore, U+2234 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8764 as std::ffi::c_uint,
            name: b"sim\0" as *const u8 as *const std::ffi::c_char,
            desc: b"tilde operator = varies with = similar to, U+223C ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8773 as std::ffi::c_uint,
            name: b"cong\0" as *const u8 as *const std::ffi::c_char,
            desc: b"approximately equal to, U+2245 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8776 as std::ffi::c_uint,
            name: b"asymp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"almost equal to = asymptotic to, U+2248 ISOamsr\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8800 as std::ffi::c_uint,
            name: b"ne\0" as *const u8 as *const std::ffi::c_char,
            desc: b"not equal to, U+2260 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8801 as std::ffi::c_uint,
            name: b"equiv\0" as *const u8 as *const std::ffi::c_char,
            desc: b"identical to, U+2261 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8804 as std::ffi::c_uint,
            name: b"le\0" as *const u8 as *const std::ffi::c_char,
            desc: b"less-than or equal to, U+2264 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8805 as std::ffi::c_uint,
            name: b"ge\0" as *const u8 as *const std::ffi::c_char,
            desc: b"greater-than or equal to, U+2265 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8834 as std::ffi::c_uint,
            name: b"sub\0" as *const u8 as *const std::ffi::c_char,
            desc: b"subset of, U+2282 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8835 as std::ffi::c_uint,
            name: b"sup\0" as *const u8 as *const std::ffi::c_char,
            desc: b"superset of, U+2283 ISOtech\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8836 as std::ffi::c_uint,
            name: b"nsub\0" as *const u8 as *const std::ffi::c_char,
            desc: b"not a subset of, U+2284 ISOamsn\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8838 as std::ffi::c_uint,
            name: b"sube\0" as *const u8 as *const std::ffi::c_char,
            desc: b"subset of or equal to, U+2286 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8839 as std::ffi::c_uint,
            name: b"supe\0" as *const u8 as *const std::ffi::c_char,
            desc: b"superset of or equal to, U+2287 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8853 as std::ffi::c_uint,
            name: b"oplus\0" as *const u8 as *const std::ffi::c_char,
            desc: b"circled plus = direct sum, U+2295 ISOamsb\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8855 as std::ffi::c_uint,
            name: b"otimes\0" as *const u8 as *const std::ffi::c_char,
            desc: b"circled times = vector product, U+2297 ISOamsb\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8869 as std::ffi::c_uint,
            name: b"perp\0" as *const u8 as *const std::ffi::c_char,
            desc: b"up tack = orthogonal to = perpendicular, U+22A5 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8901 as std::ffi::c_uint,
            name: b"sdot\0" as *const u8 as *const std::ffi::c_char,
            desc: b"dot operator, U+22C5 ISOamsb\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8968 as std::ffi::c_uint,
            name: b"lceil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left ceiling = apl upstile, U+2308 ISOamsc\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8969 as std::ffi::c_uint,
            name: b"rceil\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right ceiling, U+2309 ISOamsc\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8970 as std::ffi::c_uint,
            name: b"lfloor\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left floor = apl downstile, U+230A ISOamsc\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 8971 as std::ffi::c_uint,
            name: b"rfloor\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right floor, U+230B ISOamsc\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9001 as std::ffi::c_uint,
            name: b"lang\0" as *const u8 as *const std::ffi::c_char,
            desc: b"left-pointing angle bracket = bra, U+2329 ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9002 as std::ffi::c_uint,
            name: b"rang\0" as *const u8 as *const std::ffi::c_char,
            desc: b"right-pointing angle bracket = ket, U+232A ISOtech\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9674 as std::ffi::c_uint,
            name: b"loz\0" as *const u8 as *const std::ffi::c_char,
            desc: b"lozenge, U+25CA ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9824 as std::ffi::c_uint,
            name: b"spades\0" as *const u8 as *const std::ffi::c_char,
            desc: b"black spade suit, U+2660 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9827 as std::ffi::c_uint,
            name: b"clubs\0" as *const u8 as *const std::ffi::c_char,
            desc: b"black club suit = shamrock, U+2663 ISOpub\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9829 as std::ffi::c_uint,
            name: b"hearts\0" as *const u8 as *const std::ffi::c_char,
            desc: b"black heart suit = valentine, U+2665 ISOpub\0" as *const u8
                as *const std::ffi::c_char,
        };
        init
    },
    {
        let mut init = _htmlEntityDesc {
            value: 9830 as std::ffi::c_uint,
            name: b"diams\0" as *const u8 as *const std::ffi::c_char,
            desc: b"black diamond suit, U+2666 ISOpub\0" as *const u8 as *const std::ffi::c_char,
        };
        init
    },
];
#[no_mangle]
#[c2rust::src_loc = "1933:1"]
pub unsafe extern "C" fn htmlEntityLookup(mut name: *const xmlChar) -> *const htmlEntityDesc {
    let mut i: std::ffi::c_uint = 0;
    i = 0 as std::ffi::c_uint;
    while (i as std::ffi::c_ulong)
        < (::core::mem::size_of::<[htmlEntityDesc; 253]>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<htmlEntityDesc>() as std::ffi::c_ulong)
    {
        if xmlStrEqual(name, html40EntitiesTable[i as usize].name as *mut xmlChar) != 0 {
            return &*html40EntitiesTable.as_ptr().offset(i as isize) as *const htmlEntityDesc
                as htmlEntityDescPtr as *const htmlEntityDesc;
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as *const htmlEntityDesc;
}
#[no_mangle]
#[c2rust::src_loc = "1956:1"]
pub unsafe extern "C" fn htmlEntityValueLookup(
    mut value: std::ffi::c_uint,
) -> *const htmlEntityDesc {
    let mut i: std::ffi::c_uint = 0;
    i = 0 as std::ffi::c_uint;
    while (i as std::ffi::c_ulong)
        < (::core::mem::size_of::<[htmlEntityDesc; 253]>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<htmlEntityDesc>() as std::ffi::c_ulong)
    {
        if html40EntitiesTable[i as usize].value >= value {
            if html40EntitiesTable[i as usize].value > value {
                break;
            }
            return &*html40EntitiesTable.as_ptr().offset(i as isize) as *const htmlEntityDesc
                as htmlEntityDescPtr as *const htmlEntityDesc;
        } else {
            i = i.wrapping_add(1);
            i;
        }
    }
    return 0 as *const htmlEntityDesc;
}
#[no_mangle]
#[c2rust::src_loc = "1986:1"]
pub unsafe extern "C" fn UTF8ToHtml(
    mut out: *mut std::ffi::c_uchar,
    mut outlen: *mut std::ffi::c_int,
    mut in_0: *const std::ffi::c_uchar,
    mut inlen: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut processed: *const std::ffi::c_uchar = in_0;
    let mut outend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    let mut outstart: *const std::ffi::c_uchar = out;
    let mut instart: *const std::ffi::c_uchar = in_0;
    let mut inend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    let mut c: std::ffi::c_uint = 0;
    let mut d: std::ffi::c_uint = 0;
    let mut trailing: std::ffi::c_int = 0;
    if out.is_null() || outlen.is_null() || inlen.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if in_0.is_null() {
        *outlen = 0 as std::ffi::c_int;
        *inlen = 0 as std::ffi::c_int;
        return 0 as std::ffi::c_int;
    }
    inend = in_0.offset(*inlen as isize);
    outend = out.offset(*outlen as isize);
    while in_0 < inend {
        let fresh5 = in_0;
        in_0 = in_0.offset(1);
        d = *fresh5 as std::ffi::c_uint;
        if d < 0x80 as std::ffi::c_uint {
            c = d;
            trailing = 0 as std::ffi::c_int;
        } else if d < 0xc0 as std::ffi::c_uint {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
            return -(2 as std::ffi::c_int);
        } else if d < 0xe0 as std::ffi::c_uint {
            c = d & 0x1f as std::ffi::c_uint;
            trailing = 1 as std::ffi::c_int;
        } else if d < 0xf0 as std::ffi::c_uint {
            c = d & 0xf as std::ffi::c_uint;
            trailing = 2 as std::ffi::c_int;
        } else if d < 0xf8 as std::ffi::c_uint {
            c = d & 0x7 as std::ffi::c_uint;
            trailing = 3 as std::ffi::c_int;
        } else {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
            return -(2 as std::ffi::c_int);
        }
        if (inend.offset_from(in_0) as std::ffi::c_long) < trailing as std::ffi::c_long {
            break;
        }
        while trailing != 0 {
            if in_0 >= inend || {
                let fresh6 = in_0;
                in_0 = in_0.offset(1);
                d = *fresh6 as std::ffi::c_uint;
                d & 0xc0 as std::ffi::c_uint != 0x80 as std::ffi::c_uint
            } {
                break;
            }
            c <<= 6 as std::ffi::c_int;
            c |= d & 0x3f as std::ffi::c_uint;
            trailing -= 1;
            trailing;
        }
        if c < 0x80 as std::ffi::c_uint {
            if out.offset(1 as std::ffi::c_int as isize) >= outend as *mut std::ffi::c_uchar {
                break;
            }
            let fresh7 = out;
            out = out.offset(1);
            *fresh7 = c as std::ffi::c_uchar;
        } else {
            let mut len: std::ffi::c_int = 0;
            let mut ent: *const htmlEntityDesc = 0 as *const htmlEntityDesc;
            let mut cp: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
            let mut nbuf: [std::ffi::c_char; 16] = [0; 16];
            ent = htmlEntityValueLookup(c);
            if ent.is_null() {
                snprintf(
                    nbuf.as_mut_ptr(),
                    ::core::mem::size_of::<[std::ffi::c_char; 16]>() as size_t,
                    b"#%u\0" as *const u8 as *const std::ffi::c_char,
                    c,
                );
                cp = nbuf.as_mut_ptr();
            } else {
                cp = (*ent).name;
            }
            len = strlen(cp) as std::ffi::c_int;
            if out
                .offset(2 as std::ffi::c_int as isize)
                .offset(len as isize)
                >= outend as *mut std::ffi::c_uchar
            {
                break;
            }
            let fresh8 = out;
            out = out.offset(1);
            *fresh8 = '&' as i32 as std::ffi::c_uchar;
            memcpy(
                out as *mut std::ffi::c_void,
                cp as *const std::ffi::c_void,
                len as size_t,
            );
            out = out.offset(len as isize);
            let fresh9 = out;
            out = out.offset(1);
            *fresh9 = ';' as i32 as std::ffi::c_uchar;
        }
        processed = in_0;
    }
    *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
    *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2090:1"]
pub unsafe extern "C" fn htmlEncodeEntities(
    mut out: *mut std::ffi::c_uchar,
    mut outlen: *mut std::ffi::c_int,
    mut in_0: *const std::ffi::c_uchar,
    mut inlen: *mut std::ffi::c_int,
    mut quoteChar: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut processed: *const std::ffi::c_uchar = in_0;
    let mut outend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    let mut outstart: *const std::ffi::c_uchar = out;
    let mut instart: *const std::ffi::c_uchar = in_0;
    let mut inend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    let mut c: std::ffi::c_uint = 0;
    let mut d: std::ffi::c_uint = 0;
    let mut trailing: std::ffi::c_int = 0;
    if out.is_null() || outlen.is_null() || inlen.is_null() || in_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    outend = out.offset(*outlen as isize);
    inend = in_0.offset(*inlen as isize);
    while in_0 < inend {
        let fresh10 = in_0;
        in_0 = in_0.offset(1);
        d = *fresh10 as std::ffi::c_uint;
        if d < 0x80 as std::ffi::c_uint {
            c = d;
            trailing = 0 as std::ffi::c_int;
        } else if d < 0xc0 as std::ffi::c_uint {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
            return -(2 as std::ffi::c_int);
        } else if d < 0xe0 as std::ffi::c_uint {
            c = d & 0x1f as std::ffi::c_uint;
            trailing = 1 as std::ffi::c_int;
        } else if d < 0xf0 as std::ffi::c_uint {
            c = d & 0xf as std::ffi::c_uint;
            trailing = 2 as std::ffi::c_int;
        } else if d < 0xf8 as std::ffi::c_uint {
            c = d & 0x7 as std::ffi::c_uint;
            trailing = 3 as std::ffi::c_int;
        } else {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
            return -(2 as std::ffi::c_int);
        }
        if (inend.offset_from(in_0) as std::ffi::c_long) < trailing as std::ffi::c_long {
            break;
        }
        loop {
            let fresh11 = trailing;
            trailing = trailing - 1;
            if !(fresh11 != 0) {
                break;
            }
            let fresh12 = in_0;
            in_0 = in_0.offset(1);
            d = *fresh12 as std::ffi::c_uint;
            if d & 0xc0 as std::ffi::c_uint != 0x80 as std::ffi::c_uint {
                *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
                *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
                return -(2 as std::ffi::c_int);
            }
            c <<= 6 as std::ffi::c_int;
            c |= d & 0x3f as std::ffi::c_uint;
        }
        if c < 0x80 as std::ffi::c_uint
            && c != quoteChar as std::ffi::c_uint
            && c != '&' as i32 as std::ffi::c_uint
            && c != '<' as i32 as std::ffi::c_uint
            && c != '>' as i32 as std::ffi::c_uint
        {
            if out >= outend as *mut std::ffi::c_uchar {
                break;
            }
            let fresh13 = out;
            out = out.offset(1);
            *fresh13 = c as std::ffi::c_uchar;
        } else {
            let mut ent: *const htmlEntityDesc = 0 as *const htmlEntityDesc;
            let mut cp: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
            let mut nbuf: [std::ffi::c_char; 16] = [0; 16];
            let mut len: std::ffi::c_int = 0;
            ent = htmlEntityValueLookup(c);
            if ent.is_null() {
                snprintf(
                    nbuf.as_mut_ptr(),
                    ::core::mem::size_of::<[std::ffi::c_char; 16]>() as size_t,
                    b"#%u\0" as *const u8 as *const std::ffi::c_char,
                    c,
                );
                cp = nbuf.as_mut_ptr();
            } else {
                cp = (*ent).name;
            }
            len = strlen(cp) as std::ffi::c_int;
            if out
                .offset(2 as std::ffi::c_int as isize)
                .offset(len as isize)
                > outend as *mut std::ffi::c_uchar
            {
                break;
            }
            let fresh14 = out;
            out = out.offset(1);
            *fresh14 = '&' as i32 as std::ffi::c_uchar;
            memcpy(
                out as *mut std::ffi::c_void,
                cp as *const std::ffi::c_void,
                len as size_t,
            );
            out = out.offset(len as isize);
            let fresh15 = out;
            out = out.offset(1);
            *fresh15 = ';' as i32 as std::ffi::c_uchar;
        }
        processed = in_0;
    }
    *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
    *inlen = processed.offset_from(instart) as std::ffi::c_long as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2187:1"]
unsafe extern "C" fn htmlNewInputStream(mut ctxt: htmlParserCtxtPtr) -> htmlParserInputPtr {
    let mut input: htmlParserInputPtr = 0 as *mut xmlParserInput;
    input = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<htmlParserInput>() as size_t
    ) as xmlParserInputPtr as htmlParserInputPtr;
    if input.is_null() {
        htmlErrMemory(
            ctxt as xmlParserCtxtPtr,
            b"couldn't allocate a new input stream\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as htmlParserInputPtr;
    }
    memset(
        input as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<htmlParserInput>() as size_t,
    );
    (*input).filename = 0 as *const std::ffi::c_char;
    (*input).directory = 0 as *const std::ffi::c_char;
    (*input).base = 0 as *const xmlChar;
    (*input).cur = 0 as *const xmlChar;
    (*input).buf = 0 as xmlParserInputBufferPtr;
    (*input).line = 1 as std::ffi::c_int;
    (*input).col = 1 as std::ffi::c_int;
    (*input).buf = 0 as xmlParserInputBufferPtr;
    (*input).free = None;
    (*input).version = 0 as *const xmlChar;
    (*input).consumed = 0 as std::ffi::c_ulong;
    (*input).length = 0 as std::ffi::c_int;
    return input;
}
#[c2rust::src_loc = "2225:20"]
static mut allowPCData: [*const std::ffi::c_char; 53] = [
    b"a\0" as *const u8 as *const std::ffi::c_char,
    b"abbr\0" as *const u8 as *const std::ffi::c_char,
    b"acronym\0" as *const u8 as *const std::ffi::c_char,
    b"address\0" as *const u8 as *const std::ffi::c_char,
    b"applet\0" as *const u8 as *const std::ffi::c_char,
    b"b\0" as *const u8 as *const std::ffi::c_char,
    b"bdo\0" as *const u8 as *const std::ffi::c_char,
    b"big\0" as *const u8 as *const std::ffi::c_char,
    b"blockquote\0" as *const u8 as *const std::ffi::c_char,
    b"body\0" as *const u8 as *const std::ffi::c_char,
    b"button\0" as *const u8 as *const std::ffi::c_char,
    b"caption\0" as *const u8 as *const std::ffi::c_char,
    b"center\0" as *const u8 as *const std::ffi::c_char,
    b"cite\0" as *const u8 as *const std::ffi::c_char,
    b"code\0" as *const u8 as *const std::ffi::c_char,
    b"dd\0" as *const u8 as *const std::ffi::c_char,
    b"del\0" as *const u8 as *const std::ffi::c_char,
    b"dfn\0" as *const u8 as *const std::ffi::c_char,
    b"div\0" as *const u8 as *const std::ffi::c_char,
    b"dt\0" as *const u8 as *const std::ffi::c_char,
    b"em\0" as *const u8 as *const std::ffi::c_char,
    b"font\0" as *const u8 as *const std::ffi::c_char,
    b"form\0" as *const u8 as *const std::ffi::c_char,
    b"h1\0" as *const u8 as *const std::ffi::c_char,
    b"h2\0" as *const u8 as *const std::ffi::c_char,
    b"h3\0" as *const u8 as *const std::ffi::c_char,
    b"h4\0" as *const u8 as *const std::ffi::c_char,
    b"h5\0" as *const u8 as *const std::ffi::c_char,
    b"h6\0" as *const u8 as *const std::ffi::c_char,
    b"i\0" as *const u8 as *const std::ffi::c_char,
    b"iframe\0" as *const u8 as *const std::ffi::c_char,
    b"ins\0" as *const u8 as *const std::ffi::c_char,
    b"kbd\0" as *const u8 as *const std::ffi::c_char,
    b"label\0" as *const u8 as *const std::ffi::c_char,
    b"legend\0" as *const u8 as *const std::ffi::c_char,
    b"li\0" as *const u8 as *const std::ffi::c_char,
    b"noframes\0" as *const u8 as *const std::ffi::c_char,
    b"noscript\0" as *const u8 as *const std::ffi::c_char,
    b"object\0" as *const u8 as *const std::ffi::c_char,
    b"p\0" as *const u8 as *const std::ffi::c_char,
    b"pre\0" as *const u8 as *const std::ffi::c_char,
    b"q\0" as *const u8 as *const std::ffi::c_char,
    b"s\0" as *const u8 as *const std::ffi::c_char,
    b"samp\0" as *const u8 as *const std::ffi::c_char,
    b"small\0" as *const u8 as *const std::ffi::c_char,
    b"span\0" as *const u8 as *const std::ffi::c_char,
    b"strike\0" as *const u8 as *const std::ffi::c_char,
    b"strong\0" as *const u8 as *const std::ffi::c_char,
    b"td\0" as *const u8 as *const std::ffi::c_char,
    b"th\0" as *const u8 as *const std::ffi::c_char,
    b"tt\0" as *const u8 as *const std::ffi::c_char,
    b"u\0" as *const u8 as *const std::ffi::c_char,
    b"var\0" as *const u8 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "2245:1"]
unsafe extern "C" fn areBlanks(
    mut ctxt: htmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_uint = 0;
    let mut j: std::ffi::c_int = 0;
    let mut lastChild: xmlNodePtr = 0 as *mut xmlNode;
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    j = 0 as std::ffi::c_int;
    while j < len {
        if !(*str.offset(j as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str.offset(j as isize) as std::ffi::c_int
                && *str.offset(j as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str.offset(j as isize) as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            return 0 as std::ffi::c_int;
        }
        j += 1;
        j;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32 {
        return 0 as std::ffi::c_int;
    }
    if ((*ctxt).name).is_null() {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        (*ctxt).name,
        b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        (*ctxt).name,
        b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        (*ctxt).name,
        b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
        && !((*ctxt).myDoc).is_null()
    {
        dtd = xmlGetIntSubset((*ctxt).myDoc as *const xmlDoc);
        if !dtd.is_null() && !((*dtd).ExternalID).is_null() {
            if xmlStrcasecmp(
                (*dtd).ExternalID,
                b"-//W3C//DTD HTML 4.01//EN\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
            ) == 0
                || xmlStrcasecmp(
                    (*dtd).ExternalID,
                    b"-//W3C//DTD HTML 4//EN\0" as *const u8 as *const std::ffi::c_char
                        as *mut xmlChar,
                ) == 0
            {
                return 1 as std::ffi::c_int;
            }
        }
    }
    if ((*ctxt).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    lastChild = xmlGetLastChild((*ctxt).node as *const xmlNode);
    while !lastChild.is_null()
        && (*lastChild).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        lastChild = (*lastChild).prev as xmlNodePtr;
    }
    if lastChild.is_null() {
        if (*(*ctxt).node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*(*ctxt).node).content).is_null()
        {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_uint;
        while
            (i as std::ffi::c_ulong)
                < (::core::mem::size_of::<[*const std::ffi::c_char; 53]>() as std::ffi::c_ulong)
                    .wrapping_div(
                        ::core::mem::size_of::<*const std::ffi::c_char>() as std::ffi::c_ulong
                    )
        {
            if xmlStrEqual((*ctxt).name, allowPCData[i as usize] as *mut xmlChar) != 0 {
                return 0 as std::ffi::c_int;
            }
            i = i.wrapping_add(1);
            i;
        }
    } else if xmlNodeIsText(lastChild as *const xmlNode) != 0 {
        return 0 as std::ffi::c_int;
    } else {
        i = 0 as std::ffi::c_uint;
        while
            (i as std::ffi::c_ulong)
                < (::core::mem::size_of::<[*const std::ffi::c_char; 53]>() as std::ffi::c_ulong)
                    .wrapping_div(
                        ::core::mem::size_of::<*const std::ffi::c_char>() as std::ffi::c_ulong
                    )
        {
            if xmlStrEqual((*lastChild).name, allowPCData[i as usize] as *mut xmlChar) != 0 {
                return 0 as std::ffi::c_int;
            }
            i = i.wrapping_add(1);
            i;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2311:1"]
pub unsafe extern "C" fn htmlNewDocNoDtD(
    mut URI: *const xmlChar,
    mut ExternalID: *const xmlChar,
) -> htmlDocPtr {
    let mut cur: xmlDocPtr = 0 as *mut xmlDoc;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlDoc>() as size_t)
        as xmlDocPtr;
    if cur.is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"HTML document creation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as htmlDocPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlDoc>() as size_t,
    );
    (*cur).type_0 = XML_HTML_DOCUMENT_NODE;
    (*cur).version = 0 as *const xmlChar;
    (*cur).intSubset = 0 as *mut _xmlDtd;
    (*cur).doc = cur as *mut _xmlDoc;
    (*cur).name = 0 as *mut std::ffi::c_char;
    (*cur).children = 0 as *mut _xmlNode;
    (*cur).extSubset = 0 as *mut _xmlDtd;
    (*cur).oldNs = 0 as *mut _xmlNs;
    (*cur).encoding = 0 as *const xmlChar;
    (*cur).standalone = 1 as std::ffi::c_int;
    (*cur).compression = 0 as std::ffi::c_int;
    (*cur).ids = 0 as *mut std::ffi::c_void;
    (*cur).refs = 0 as *mut std::ffi::c_void;
    (*cur)._private = 0 as *mut std::ffi::c_void;
    (*cur).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
    (*cur).properties = XML_DOC_HTML as std::ffi::c_int | XML_DOC_USERBUILT as std::ffi::c_int;
    if !ExternalID.is_null() || !URI.is_null() {
        xmlCreateIntSubset(
            cur,
            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ExternalID,
            URI,
        );
    }
    return cur as htmlDocPtr;
}
#[no_mangle]
#[c2rust::src_loc = "2356:1"]
pub unsafe extern "C" fn htmlNewDoc(
    mut URI: *const xmlChar,
    mut ExternalID: *const xmlChar,
) -> htmlDocPtr {
    if URI.is_null() && ExternalID.is_null() {
        return htmlNewDocNoDtD(
            b"http://www.w3.org/TR/REC-html40/loose.dtd\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
            b"-//W3C//DTD HTML 4.0 Transitional//EN\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        );
    }
    return htmlNewDocNoDtD(URI, ExternalID);
}
#[c2rust::src_loc = "2392:1"]
unsafe extern "C" fn htmlParseHTMLName(mut ctxt: htmlParserCtxtPtr) -> *const xmlChar {
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut loc: [xmlChar; 100] = [0; 100];
    if !(0x41 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0x5a as std::ffi::c_int
        || 0x61 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0x7a as std::ffi::c_int)
        && *(*(*ctxt).input).cur as std::ffi::c_int != '_' as i32
        && *(*(*ctxt).input).cur as std::ffi::c_int != ':' as i32
        && *(*(*ctxt).input).cur as std::ffi::c_int != '.' as i32
    {
        return 0 as *const xmlChar;
    }
    while i < HTML_PARSER_BUFFER_SIZE
        && (0x41 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0x7a as std::ffi::c_int
            || 0x30 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0x39 as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == ':' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '-' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '_' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '.' as i32)
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int >= 'A' as i32
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 'Z' as i32
        {
            loc[i as usize] =
                (*(*(*ctxt).input).cur as std::ffi::c_int + 0x20 as std::ffi::c_int) as xmlChar;
        } else {
            loc[i as usize] = *(*(*ctxt).input).cur as std::ffi::c_int as xmlChar;
        }
        i += 1;
        i;
        xmlNextChar(ctxt as xmlParserCtxtPtr);
    }
    return xmlDictLookup((*ctxt).dict, loc.as_mut_ptr(), i);
}
#[c2rust::src_loc = "2426:1"]
unsafe extern "C" fn htmlParseHTMLName_nonInvasive(mut ctxt: htmlParserCtxtPtr) -> *const xmlChar {
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut loc: [xmlChar; 100] = [0; 100];
    if !(0x41 as std::ffi::c_int
        <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            <= 0x5a as std::ffi::c_int
        || 0x61 as std::ffi::c_int
            <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                <= 0x7a as std::ffi::c_int)
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != '_' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != ':' as i32
    {
        return 0 as *const xmlChar;
    }
    while i < HTML_PARSER_BUFFER_SIZE
        && (0x41 as std::ffi::c_int
            <= *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
            && *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                    as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                    as std::ffi::c_int
                    <= 0x7a as std::ffi::c_int
            || 0x30 as std::ffi::c_int
                <= *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                    as std::ffi::c_int
                && *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                    as std::ffi::c_int
                    <= 0x39 as std::ffi::c_int
            || *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                == ':' as i32
            || *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                == '-' as i32
            || *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                == '_' as i32)
    {
        if *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize) as std::ffi::c_int
            >= 'A' as i32
            && *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                <= 'Z' as i32
        {
            loc[i as usize] = (*((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize)
                as std::ffi::c_int
                + 0x20 as std::ffi::c_int) as xmlChar;
        } else {
            loc[i as usize] = *((*(*ctxt).input).cur).offset((1 as std::ffi::c_int + i) as isize);
        }
        i += 1;
        i;
    }
    return xmlDictLookup((*ctxt).dict, loc.as_mut_ptr(), i);
}
#[c2rust::src_loc = "2455:1"]
unsafe extern "C" fn htmlParseName(mut ctxt: htmlParserCtxtPtr) -> *const xmlChar {
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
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
        if in_0 == (*(*ctxt).input).end {
            return 0 as *const xmlChar;
        }
        if *in_0 as std::ffi::c_int > 0 as std::ffi::c_int
            && (*in_0 as std::ffi::c_int) < 0x80 as std::ffi::c_int
        {
            count = in_0.offset_from((*(*ctxt).input).cur) as std::ffi::c_long as std::ffi::c_int;
            ret = xmlDictLookup((*ctxt).dict, (*(*ctxt).input).cur, count);
            (*(*ctxt).input).cur = in_0;
            (*ctxt).nbChars += count as std::ffi::c_long;
            (*(*ctxt).input).col += count;
            return ret;
        }
    }
    return htmlParseNameComplex(ctxt as xmlParserCtxtPtr);
}
#[c2rust::src_loc = "2493:1"]
unsafe extern "C" fn htmlParseNameComplex(mut ctxt: xmlParserCtxtPtr) -> *const xmlChar {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut base: *const xmlChar = (*(*ctxt).input).base;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    c = htmlCurrentChar(ctxt, &mut l);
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
            }) != 0)
    {
        let fresh16 = count;
        count = count + 1;
        if fresh16 > 100 as std::ffi::c_int {
            count = 0 as std::ffi::c_int;
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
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
        (*ctxt).token = 0 as std::ffi::c_int;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        c = htmlCurrentChar(ctxt, &mut l);
        if (*(*ctxt).input).base != base {
            return htmlParseNameComplex(ctxt);
        }
    }
    if (((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long)
        < len as std::ffi::c_long
    {
        htmlParseErr(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"unexpected change of input buffer\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as *const xmlChar;
    }
    return xmlDictLookup(
        (*ctxt).dict,
        ((*(*ctxt).input).cur).offset(-(len as isize)),
        len,
    );
}
#[c2rust::src_loc = "2555:1"]
unsafe extern "C" fn htmlParseHTMLAttribute(
    mut ctxt: htmlParserCtxtPtr,
    stop: xmlChar,
) -> *mut xmlChar {
    let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
    let mut buffer_size: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut out: *mut xmlChar = 0 as *mut xmlChar;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut ent: *const htmlEntityDesc = 0 as *const htmlEntityDesc;
    buffer_size = HTML_PARSER_BUFFER_SIZE;
    buffer = xmlMallocAtomic.expect("non-null function pointer")(
        (buffer_size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buffer.is_null() {
        htmlErrMemory(
            ctxt as xmlParserCtxtPtr,
            b"buffer allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    out = buffer;
    while *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int != stop as std::ffi::c_int
    {
        if stop as std::ffi::c_int == 0 as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32
        {
            break;
        }
        if stop as std::ffi::c_int == 0 as std::ffi::c_int
            && (*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                    && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            break;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32 {
            if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '#' as i32
            {
                let mut c: std::ffi::c_uint = 0;
                let mut bits: std::ffi::c_int = 0;
                c = htmlParseCharRef(ctxt) as std::ffi::c_uint;
                if c < 0x80 as std::ffi::c_uint {
                    let fresh17 = out;
                    out = out.offset(1);
                    *fresh17 = c as xmlChar;
                    bits = -(6 as std::ffi::c_int);
                } else if c < 0x800 as std::ffi::c_uint {
                    let fresh18 = out;
                    out = out.offset(1);
                    *fresh18 = (c >> 6 as std::ffi::c_int & 0x1f as std::ffi::c_uint
                        | 0xc0 as std::ffi::c_uint) as xmlChar;
                    bits = 0 as std::ffi::c_int;
                } else if c < 0x10000 as std::ffi::c_uint {
                    let fresh19 = out;
                    out = out.offset(1);
                    *fresh19 = (c >> 12 as std::ffi::c_int & 0xf as std::ffi::c_uint
                        | 0xe0 as std::ffi::c_uint) as xmlChar;
                    bits = 6 as std::ffi::c_int;
                } else {
                    let fresh20 = out;
                    out = out.offset(1);
                    *fresh20 = (c >> 18 as std::ffi::c_int & 0x7 as std::ffi::c_uint
                        | 0xf0 as std::ffi::c_uint) as xmlChar;
                    bits = 12 as std::ffi::c_int;
                }
                while bits >= 0 as std::ffi::c_int {
                    let fresh21 = out;
                    out = out.offset(1);
                    *fresh21 = (c >> bits & 0x3f as std::ffi::c_uint | 0x80 as std::ffi::c_uint)
                        as xmlChar;
                    bits -= 6 as std::ffi::c_int;
                }
                if out.offset_from(buffer) as std::ffi::c_long
                    > (buffer_size - 100 as std::ffi::c_int) as std::ffi::c_long
                {
                    let mut indx: std::ffi::c_int =
                        out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    buffer_size *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        (buffer_size as size_t)
                            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        htmlErrMemory(
                            ctxt as xmlParserCtxtPtr,
                            b"growing buffer\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        return 0 as *mut xmlChar;
                    }
                    buffer = tmp;
                    out = &mut *buffer.offset(indx as isize) as *mut xmlChar;
                }
            } else {
                ent = htmlParseEntityRef(ctxt, &mut name);
                if name.is_null() {
                    let fresh22 = out;
                    out = out.offset(1);
                    *fresh22 = '&' as i32 as xmlChar;
                    if out.offset_from(buffer) as std::ffi::c_long
                        > (buffer_size - 100 as std::ffi::c_int) as std::ffi::c_long
                    {
                        let mut indx_0: std::ffi::c_int =
                            out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
                        let mut tmp_0: *mut xmlChar = 0 as *mut xmlChar;
                        buffer_size *= 2 as std::ffi::c_int;
                        tmp_0 = xmlRealloc.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                            (buffer_size as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                        ) as *mut xmlChar;
                        if tmp_0.is_null() {
                            htmlErrMemory(
                                ctxt as xmlParserCtxtPtr,
                                b"growing buffer\n\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(
                                buffer as *mut std::ffi::c_void,
                            );
                            return 0 as *mut xmlChar;
                        }
                        buffer = tmp_0;
                        out = &mut *buffer.offset(indx_0 as isize) as *mut xmlChar;
                    }
                } else if ent.is_null() {
                    let fresh23 = out;
                    out = out.offset(1);
                    *fresh23 = '&' as i32 as xmlChar;
                    cur = name;
                    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                        if out.offset_from(buffer) as std::ffi::c_long
                            > (buffer_size - 100 as std::ffi::c_int) as std::ffi::c_long
                        {
                            let mut indx_1: std::ffi::c_int =
                                out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
                            let mut tmp_1: *mut xmlChar = 0 as *mut xmlChar;
                            buffer_size *= 2 as std::ffi::c_int;
                            tmp_1 = xmlRealloc.expect("non-null function pointer")(
                                buffer as *mut std::ffi::c_void,
                                (buffer_size as size_t)
                                    .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                            ) as *mut xmlChar;
                            if tmp_1.is_null() {
                                htmlErrMemory(
                                    ctxt as xmlParserCtxtPtr,
                                    b"growing buffer\n\0" as *const u8 as *const std::ffi::c_char,
                                );
                                xmlFree.expect("non-null function pointer")(
                                    buffer as *mut std::ffi::c_void,
                                );
                                return 0 as *mut xmlChar;
                            }
                            buffer = tmp_1;
                            out = &mut *buffer.offset(indx_1 as isize) as *mut xmlChar;
                        }
                        let fresh24 = cur;
                        cur = cur.offset(1);
                        let fresh25 = out;
                        out = out.offset(1);
                        *fresh25 = *fresh24;
                    }
                } else {
                    let mut c_0: std::ffi::c_uint = 0;
                    let mut bits_0: std::ffi::c_int = 0;
                    if out.offset_from(buffer) as std::ffi::c_long
                        > (buffer_size - 100 as std::ffi::c_int) as std::ffi::c_long
                    {
                        let mut indx_2: std::ffi::c_int =
                            out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
                        let mut tmp_2: *mut xmlChar = 0 as *mut xmlChar;
                        buffer_size *= 2 as std::ffi::c_int;
                        tmp_2 = xmlRealloc.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                            (buffer_size as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                        ) as *mut xmlChar;
                        if tmp_2.is_null() {
                            htmlErrMemory(
                                ctxt as xmlParserCtxtPtr,
                                b"growing buffer\n\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(
                                buffer as *mut std::ffi::c_void,
                            );
                            return 0 as *mut xmlChar;
                        }
                        buffer = tmp_2;
                        out = &mut *buffer.offset(indx_2 as isize) as *mut xmlChar;
                    }
                    c_0 = (*ent).value;
                    if c_0 < 0x80 as std::ffi::c_uint {
                        let fresh26 = out;
                        out = out.offset(1);
                        *fresh26 = c_0 as xmlChar;
                        bits_0 = -(6 as std::ffi::c_int);
                    } else if c_0 < 0x800 as std::ffi::c_uint {
                        let fresh27 = out;
                        out = out.offset(1);
                        *fresh27 = (c_0 >> 6 as std::ffi::c_int & 0x1f as std::ffi::c_uint
                            | 0xc0 as std::ffi::c_uint)
                            as xmlChar;
                        bits_0 = 0 as std::ffi::c_int;
                    } else if c_0 < 0x10000 as std::ffi::c_uint {
                        let fresh28 = out;
                        out = out.offset(1);
                        *fresh28 = (c_0 >> 12 as std::ffi::c_int & 0xf as std::ffi::c_uint
                            | 0xe0 as std::ffi::c_uint)
                            as xmlChar;
                        bits_0 = 6 as std::ffi::c_int;
                    } else {
                        let fresh29 = out;
                        out = out.offset(1);
                        *fresh29 = (c_0 >> 18 as std::ffi::c_int & 0x7 as std::ffi::c_uint
                            | 0xf0 as std::ffi::c_uint)
                            as xmlChar;
                        bits_0 = 12 as std::ffi::c_int;
                    }
                    while bits_0 >= 0 as std::ffi::c_int {
                        let fresh30 = out;
                        out = out.offset(1);
                        *fresh30 = (c_0 >> bits_0 & 0x3f as std::ffi::c_uint
                            | 0x80 as std::ffi::c_uint)
                            as xmlChar;
                        bits_0 -= 6 as std::ffi::c_int;
                    }
                }
            }
        } else {
            let mut c_1: std::ffi::c_uint = 0;
            let mut bits_1: std::ffi::c_int = 0;
            let mut l: std::ffi::c_int = 0;
            if out.offset_from(buffer) as std::ffi::c_long
                > (buffer_size - 100 as std::ffi::c_int) as std::ffi::c_long
            {
                let mut indx_3: std::ffi::c_int =
                    out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
                let mut tmp_3: *mut xmlChar = 0 as *mut xmlChar;
                buffer_size *= 2 as std::ffi::c_int;
                tmp_3 = xmlRealloc.expect("non-null function pointer")(
                    buffer as *mut std::ffi::c_void,
                    (buffer_size as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                ) as *mut xmlChar;
                if tmp_3.is_null() {
                    htmlErrMemory(
                        ctxt as xmlParserCtxtPtr,
                        b"growing buffer\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                    return 0 as *mut xmlChar;
                }
                buffer = tmp_3;
                out = &mut *buffer.offset(indx_3 as isize) as *mut xmlChar;
            }
            c_1 = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l) as std::ffi::c_uint;
            if c_1 < 0x80 as std::ffi::c_uint {
                let fresh31 = out;
                out = out.offset(1);
                *fresh31 = c_1 as xmlChar;
                bits_1 = -(6 as std::ffi::c_int);
            } else if c_1 < 0x800 as std::ffi::c_uint {
                let fresh32 = out;
                out = out.offset(1);
                *fresh32 = (c_1 >> 6 as std::ffi::c_int & 0x1f as std::ffi::c_uint
                    | 0xc0 as std::ffi::c_uint) as xmlChar;
                bits_1 = 0 as std::ffi::c_int;
            } else if c_1 < 0x10000 as std::ffi::c_uint {
                let fresh33 = out;
                out = out.offset(1);
                *fresh33 = (c_1 >> 12 as std::ffi::c_int & 0xf as std::ffi::c_uint
                    | 0xe0 as std::ffi::c_uint) as xmlChar;
                bits_1 = 6 as std::ffi::c_int;
            } else {
                let fresh34 = out;
                out = out.offset(1);
                *fresh34 = (c_1 >> 18 as std::ffi::c_int & 0x7 as std::ffi::c_uint
                    | 0xf0 as std::ffi::c_uint) as xmlChar;
                bits_1 = 12 as std::ffi::c_int;
            }
            while bits_1 >= 0 as std::ffi::c_int {
                let fresh35 = out;
                out = out.offset(1);
                *fresh35 = (c_1 >> bits_1 & 0x3f as std::ffi::c_uint | 0x80 as std::ffi::c_uint)
                    as xmlChar;
                bits_1 -= 6 as std::ffi::c_int;
            }
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    }
    *out = 0 as xmlChar;
    return buffer;
}
#[no_mangle]
#[c2rust::src_loc = "2695:1"]
pub unsafe extern "C" fn htmlParseEntityRef(
    mut ctxt: htmlParserCtxtPtr,
    mut str: *mut *const xmlChar,
) -> *const htmlEntityDesc {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ent: *const htmlEntityDesc = 0 as *const htmlEntityDesc;
    if !str.is_null() {
        *str = 0 as *const xmlChar;
    }
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        return 0 as *const htmlEntityDesc;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        name = htmlParseName(ctxt);
        if name.is_null() {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_NAME_REQUIRED,
                b"htmlParseEntityRef: no name\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int == ';' as i32 {
                if !str.is_null() {
                    *str = name;
                }
                ent = htmlEntityLookup(name);
                if !ent.is_null() {
                    xmlNextChar(ctxt as xmlParserCtxtPtr);
                }
            } else {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_ENTITYREF_SEMICOL_MISSING,
                    b"htmlParseEntityRef: expecting ';'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
                if !str.is_null() {
                    *str = name;
                }
            }
        }
    }
    return ent;
}
#[c2rust::src_loc = "2745:1"]
unsafe extern "C" fn htmlParseAttValue(mut ctxt: htmlParserCtxtPtr) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        ret = htmlParseHTMLAttribute(ctxt, '"' as i32 as xmlChar);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32 {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_ATTRIBUTE_NOT_FINISHED,
                b"AttValue: \" expected\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        ret = htmlParseHTMLAttribute(ctxt, '\'' as i32 as xmlChar);
        if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32 {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_ATTRIBUTE_NOT_FINISHED,
                b"AttValue: ' expected\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else {
        ret = htmlParseHTMLAttribute(ctxt, 0 as xmlChar);
        if ret.is_null() {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_ATTRIBUTE_WITHOUT_VALUE,
                b"AttValue: no value found\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
    }
    return ret;
}
#[c2rust::src_loc = "2789:1"]
unsafe extern "C" fn htmlParseSystemLiteral(mut ctxt: htmlParserCtxtPtr) -> *mut xmlChar {
    let mut len: size_t = 0 as size_t;
    let mut startPosition: size_t = 0 as size_t;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        if (*(*ctxt).input).cur < (*(*ctxt).input).base {
            return ret;
        }
        startPosition =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
            && *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32
        {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
            len = len.wrapping_add(1);
            len;
        }
        if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_LITERAL_NOT_FINISHED,
                b"Unfinished SystemLiteral\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            ret = xmlStrndup(
                ((*(*ctxt).input).base).offset(startPosition as isize),
                len as std::ffi::c_int,
            );
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        if (*(*ctxt).input).cur < (*(*ctxt).input).base {
            return ret;
        }
        startPosition =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
            && *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32
        {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
            len = len.wrapping_add(1);
            len;
        }
        if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_LITERAL_NOT_FINISHED,
                b"Unfinished SystemLiteral\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            ret = xmlStrndup(
                ((*(*ctxt).input).base).offset(startPosition as isize),
                len as std::ffi::c_int,
            );
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_LITERAL_NOT_STARTED,
            b" or ' expected\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    return ret;
}
#[c2rust::src_loc = "2849:1"]
unsafe extern "C" fn htmlParsePubidLiteral(mut ctxt: htmlParserCtxtPtr) -> *mut xmlChar {
    let mut len: size_t = 0 as size_t;
    let mut startPosition: size_t = 0 as size_t;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        if (*(*ctxt).input).cur < (*(*ctxt).input).base {
            return ret;
        }
        startPosition =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        while xmlIsPubidChar_tab[*(*(*ctxt).input).cur as std::ffi::c_int as usize] != 0 {
            len = len.wrapping_add(1);
            len;
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int != '"' as i32 {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_LITERAL_NOT_FINISHED,
                b"Unfinished PubidLiteral\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            ret = xmlStrndup(
                ((*(*ctxt).input).base).offset(startPosition as isize),
                len as std::ffi::c_int,
            );
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        if (*(*ctxt).input).cur < (*(*ctxt).input).base {
            return ret;
        }
        startPosition =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        while xmlIsPubidChar_tab[*(*(*ctxt).input).cur as std::ffi::c_int as usize]
            as std::ffi::c_int
            != 0
            && *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32
        {
            len = len.wrapping_add(1);
            len;
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int != '\'' as i32 {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_LITERAL_NOT_FINISHED,
                b"Unfinished PubidLiteral\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        } else {
            ret = xmlStrndup(
                ((*(*ctxt).input).base).offset(startPosition as isize),
                len as std::ffi::c_int,
            );
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_LITERAL_NOT_STARTED,
            b"PubidLiteral \" or ' expected\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    return ret;
}
#[c2rust::src_loc = "2923:1"]
unsafe extern "C" fn htmlParseScript(mut ctxt: htmlParserCtxtPtr) {
    let mut buf: [xmlChar; 1005] = [0; 1005];
    let mut nbchar: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlParserInputShrink((*ctxt).input);
    }
    cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
    while 0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
        || cur == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= cur
    {
        if cur == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '/' as i32
        {
            if (*ctxt).recovery != 0 {
                if xmlStrncasecmp(
                    (*ctxt).name,
                    ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize),
                    xmlStrlen((*ctxt).name),
                ) == 0 as std::ffi::c_int
                {
                    break;
                } else {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_TAG_NAME_MISMATCH,
                        b"Element %s embeds close tag\n\0" as *const u8 as *const std::ffi::c_char,
                        (*ctxt).name,
                        0 as *const xmlChar,
                    );
                }
            } else if *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                as std::ffi::c_int
                >= 'A' as i32
                && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 'Z' as i32
                || *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    >= 'a' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        <= 'z' as i32
            {
                break;
            }
        }
        if l == 1 as std::ffi::c_int {
            let fresh36 = nbchar;
            nbchar = nbchar + 1;
            buf[fresh36 as usize] = cur as xmlChar;
        } else {
            nbchar += xmlCopyChar(l, &mut *buf.as_mut_ptr().offset(nbchar as isize), cur);
        }
        if nbchar >= HTML_PARSER_BIG_BUFFER_SIZE {
            if ((*(*ctxt).sax).cdataBlock).is_some() {
                ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                    (*ctxt).userData,
                    buf.as_mut_ptr(),
                    nbchar,
                );
            } else if ((*(*ctxt).sax).characters).is_some() {
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    buf.as_mut_ptr(),
                    nbchar,
                );
            }
            nbchar = 0 as std::ffi::c_int;
        }
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*ctxt).token = 0 as std::ffi::c_int;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
    }
    if !(0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
        || cur == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= cur)
        && !(cur == 0 as std::ffi::c_int && (*ctxt).progressive != 0)
    {
        htmlParseErrInt(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INVALID_CHAR,
            b"Invalid char in CDATA 0x%X\n\0" as *const u8 as *const std::ffi::c_char,
            cur,
        );
        if (*(*ctxt).input).cur < (*(*ctxt).input).end {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    }
    if nbchar != 0 as std::ffi::c_int && !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
        if ((*(*ctxt).sax).cdataBlock).is_some() {
            ((*(*ctxt).sax).cdataBlock).expect("non-null function pointer")(
                (*ctxt).userData,
                buf.as_mut_ptr(),
                nbchar,
            );
        } else if ((*(*ctxt).sax).characters).is_some() {
            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                (*ctxt).userData,
                buf.as_mut_ptr(),
                nbchar,
            );
        }
    }
}
#[c2rust::src_loc = "3011:1"]
unsafe extern "C" fn htmlParseCharDataInternal(
    mut ctxt: htmlParserCtxtPtr,
    mut readahead: std::ffi::c_int,
) {
    let mut buf: [xmlChar; 1006] = [0; 1006];
    let mut nbchar: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut chunk: std::ffi::c_int = 0 as std::ffi::c_int;
    if readahead != 0 {
        let fresh37 = nbchar;
        nbchar = nbchar + 1;
        buf[fresh37 as usize] = readahead as xmlChar;
    }
    if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlParserInputShrink((*ctxt).input);
    }
    cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
    while (cur != '<' as i32 || (*ctxt).token == '<' as i32)
        && (cur != '&' as i32 || (*ctxt).token == '&' as i32)
        && cur != 0 as std::ffi::c_int
    {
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
            htmlParseErrInt(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_INVALID_CHAR,
                b"Invalid char in CDATA 0x%X\n\0" as *const u8 as *const std::ffi::c_char,
                cur,
            );
        } else if l == 1 as std::ffi::c_int {
            let fresh38 = nbchar;
            nbchar = nbchar + 1;
            buf[fresh38 as usize] = cur as xmlChar;
        } else {
            nbchar += xmlCopyChar(l, &mut *buf.as_mut_ptr().offset(nbchar as isize), cur);
        }
        if nbchar >= HTML_PARSER_BIG_BUFFER_SIZE {
            if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
                if areBlanks(ctxt, buf.as_mut_ptr(), nbchar) != 0 {
                    if (*ctxt).keepBlanks != 0 {
                        if ((*(*ctxt).sax).characters).is_some() {
                            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                (*ctxt).userData,
                                buf.as_mut_ptr(),
                                nbchar,
                            );
                        }
                    } else if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                        ((*(*ctxt).sax).ignorableWhitespace).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf.as_mut_ptr(),
                            nbchar,
                        );
                    }
                } else {
                    htmlCheckParagraph(ctxt);
                    if ((*(*ctxt).sax).characters).is_some() {
                        ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf.as_mut_ptr(),
                            nbchar,
                        );
                    }
                }
            }
            nbchar = 0 as std::ffi::c_int;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*ctxt).token = 0 as std::ffi::c_int;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        chunk += 1;
        chunk;
        if chunk > HTML_PARSER_BUFFER_SIZE {
            chunk = 0 as std::ffi::c_int;
            if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            {
                xmlParserInputShrink((*ctxt).input);
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
        }
        cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
        if cur == 0 as std::ffi::c_int {
            if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            {
                xmlParserInputShrink((*ctxt).input);
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
            cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
        }
    }
    if nbchar != 0 as std::ffi::c_int {
        buf[nbchar as usize] = 0 as xmlChar;
        if !((*ctxt).sax).is_null() && (*ctxt).disableSAX == 0 {
            if areBlanks(ctxt, buf.as_mut_ptr(), nbchar) != 0 {
                if (*ctxt).keepBlanks != 0 {
                    if ((*(*ctxt).sax).characters).is_some() {
                        ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                            (*ctxt).userData,
                            buf.as_mut_ptr(),
                            nbchar,
                        );
                    }
                } else if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                    ((*(*ctxt).sax).ignorableWhitespace).expect("non-null function pointer")(
                        (*ctxt).userData,
                        buf.as_mut_ptr(),
                        nbchar,
                    );
                }
            } else {
                htmlCheckParagraph(ctxt);
                if ((*(*ctxt).sax).characters).is_some() {
                    ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                        (*ctxt).userData,
                        buf.as_mut_ptr(),
                        nbchar,
                    );
                }
            }
        }
    } else if cur == 0 as std::ffi::c_int {
        (*ctxt).instate = XML_PARSER_EOF;
    }
}
#[c2rust::src_loc = "3109:1"]
unsafe extern "C" fn htmlParseCharData(mut ctxt: htmlParserCtxtPtr) {
    htmlParseCharDataInternal(ctxt, 0 as std::ffi::c_int);
}
#[c2rust::src_loc = "3131:1"]
unsafe extern "C" fn htmlParseExternalID(
    mut ctxt: htmlParserCtxtPtr,
    mut publicID: *mut *mut xmlChar,
) -> *mut xmlChar {
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    if ({
        let mut __res: std::ffi::c_int = 0;
        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
            if 0 != 0 {
                let mut __c: std::ffi::c_int = *(*(*ctxt).input).cur as std::ffi::c_int;
                __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                    __c as __int32_t
                } else {
                    *(*__ctype_toupper_loc()).offset(__c as isize)
                }) as std::ffi::c_int;
            } else {
                __res = toupper(*(*(*ctxt).input).cur as std::ffi::c_int);
            }
        } else {
            __res = *(*__ctype_toupper_loc())
                .offset(*(*(*ctxt).input).cur as std::ffi::c_int as isize)
                as std::ffi::c_int;
        }
        __res
    }) == 'S' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'Y' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'S' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'T' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(4 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'E' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(5 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'M' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'SYSTEM'\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
        URI = htmlParseSystemLiteral(ctxt);
        if URI.is_null() {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_URI_REQUIRED,
                b"htmlParseExternalID: SYSTEM, no URI\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
    } else if ({
        let mut __res: std::ffi::c_int = 0;
        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
            if 0 != 0 {
                let mut __c: std::ffi::c_int = *(*(*ctxt).input).cur as std::ffi::c_int;
                __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                    __c as __int32_t
                } else {
                    *(*__ctype_toupper_loc()).offset(__c as isize)
                }) as std::ffi::c_int;
            } else {
                __res = toupper(*(*(*ctxt).input).cur as std::ffi::c_int);
            }
        } else {
            __res = *(*__ctype_toupper_loc())
                .offset(*(*(*ctxt).input).cur as std::ffi::c_int as isize)
                as std::ffi::c_int;
        }
        __res
    }) == 'P' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'U' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'B' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'L' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(4 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'I' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(5 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'C' as i32
    {
        (*ctxt).nbChars += 6 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 6 as std::ffi::c_int;
        if !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_SPACE_REQUIRED,
                b"Space required after 'PUBLIC'\n\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
        *publicID = htmlParsePubidLiteral(ctxt);
        if (*publicID).is_null() {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_PUBID_REQUIRED,
                b"htmlParseExternalID: PUBLIC, no Public Identifier\n\0" as *const u8
                    as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
        if *(*(*ctxt).input).cur as std::ffi::c_int == '"' as i32
            || *(*(*ctxt).input).cur as std::ffi::c_int == '\'' as i32
        {
            URI = htmlParseSystemLiteral(ctxt);
        }
    }
    return URI;
}
#[c2rust::src_loc = "3180:1"]
unsafe extern "C" fn htmlParsePI(mut ctxt: htmlParserCtxtPtr) {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = HTML_PARSER_BUFFER_SIZE;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut target: *const xmlChar = 0 as *const xmlChar;
    let mut state: xmlParserInputState = XML_PARSER_START;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if (if (*ctxt).token != 0 {
        -(1 as std::ffi::c_int)
    } else {
        *(*(*ctxt).input).cur as std::ffi::c_int
    }) == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '?' as i32
    {
        state = (*ctxt).instate;
        (*ctxt).instate = XML_PARSER_PI;
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
            > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        {
            xmlParserInputShrink((*ctxt).input);
        }
        target = htmlParseName(ctxt);
        if !target.is_null() {
            if (if (*ctxt).token != 0 {
                -(1 as std::ffi::c_int)
            } else {
                *(*(*ctxt).input).cur as std::ffi::c_int
            }) == '>' as i32
            {
                (*ctxt).nbChars += 1 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 1 as std::ffi::c_int;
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
                (*ctxt).instate = state;
                return;
            }
            buf = xmlMallocAtomic.expect("non-null function pointer")(
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buf.is_null() {
                htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
                (*ctxt).instate = state;
                return;
            }
            cur = *(*(*ctxt).input).cur as std::ffi::c_int;
            if if cur < 0x100 as std::ffi::c_int {
                (cur == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                    || cur == 0xd as std::ffi::c_int) as std::ffi::c_int
            } else {
                0 as std::ffi::c_int
            } == 0
            {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_SPACE_REQUIRED,
                    b"ParsePI: PI %s space expected\n\0" as *const u8 as *const std::ffi::c_char,
                    target,
                    0 as *const xmlChar,
                );
            }
            htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
            cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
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
                && cur != '>' as i32
            {
                if len + 5 as std::ffi::c_int >= size {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    size *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buf as *mut std::ffi::c_void,
                        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        (*ctxt).instate = state;
                        return;
                    }
                    buf = tmp;
                }
                count += 1;
                count;
                if count > 50 as std::ffi::c_int {
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                    }
                    count = 0 as std::ffi::c_int;
                }
                if l == 1 as std::ffi::c_int {
                    let fresh39 = len;
                    len = len + 1;
                    *buf.offset(fresh39 as isize) = cur as xmlChar;
                } else {
                    len += xmlCopyChar(l, &mut *buf.offset(len as isize), cur);
                }
                if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                } else {
                    (*(*ctxt).input).col += 1;
                    (*(*ctxt).input).col;
                }
                (*ctxt).token = 0 as std::ffi::c_int;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                (*ctxt).nbChars += 1;
                (*ctxt).nbChars;
                cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
                if cur == 0 as std::ffi::c_int {
                    if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                    {
                        xmlParserInputShrink((*ctxt).input);
                    }
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                    }
                    cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
                }
            }
            *buf.offset(len as isize) = 0 as xmlChar;
            if cur != '>' as i32 {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_PI_NOT_FINISHED,
                    b"ParsePI: PI %s never end ...\n\0" as *const u8 as *const std::ffi::c_char,
                    target,
                    0 as *const xmlChar,
                );
            } else {
                (*ctxt).nbChars += 1 as std::ffi::c_long;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
                (*(*ctxt).input).col += 1 as std::ffi::c_int;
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
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_PI_NOT_STARTED,
                b"PI is not started correctly\0" as *const u8 as *const std::ffi::c_char,
                0 as *const xmlChar,
                0 as *const xmlChar,
            );
        }
        (*ctxt).instate = state;
    }
}
#[c2rust::src_loc = "3291:1"]
unsafe extern "C" fn htmlParseComment(mut ctxt: htmlParserCtxtPtr) {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0;
    let mut size: std::ffi::c_int = HTML_PARSER_BUFFER_SIZE;
    let mut q: std::ffi::c_int = 0;
    let mut ql: std::ffi::c_int = 0;
    let mut r: std::ffi::c_int = 0;
    let mut rl: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut state: xmlParserInputState = XML_PARSER_START;
    if (if (*ctxt).token != 0 {
        -(1 as std::ffi::c_int)
    } else {
        *(*(*ctxt).input).cur as std::ffi::c_int
    }) != '<' as i32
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
    if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
    {
        xmlParserInputShrink((*ctxt).input);
    }
    (*ctxt).nbChars += 4 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 4 as std::ffi::c_int;
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        htmlErrMemory(
            ctxt as xmlParserCtxtPtr,
            b"buffer allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        (*ctxt).instate = state;
        return;
    }
    len = 0 as std::ffi::c_int;
    *buf.offset(len as isize) = 0 as xmlChar;
    q = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut ql);
    if !(if q < 0x100 as std::ffi::c_int {
        (0x9 as std::ffi::c_int <= q && q <= 0xa as std::ffi::c_int
            || q == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= q) as std::ffi::c_int
    } else {
        (0x100 as std::ffi::c_int <= q && q <= 0xd7ff as std::ffi::c_int
            || 0xe000 as std::ffi::c_int <= q && q <= 0xfffd as std::ffi::c_int
            || 0x10000 as std::ffi::c_int <= q && q <= 0x10ffff as std::ffi::c_int)
            as std::ffi::c_int
    } == 0)
    {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
            (*(*ctxt).input).line += 1;
            (*(*ctxt).input).line;
            (*(*ctxt).input).col = 1 as std::ffi::c_int;
        } else {
            (*(*ctxt).input).col += 1;
            (*(*ctxt).input).col;
        }
        (*ctxt).token = 0 as std::ffi::c_int;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(ql as isize);
        (*ctxt).nbChars += 1;
        (*ctxt).nbChars;
        r = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut rl);
        if !(if r < 0x100 as std::ffi::c_int {
            (0x9 as std::ffi::c_int <= r && r <= 0xa as std::ffi::c_int
                || r == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= r) as std::ffi::c_int
        } else {
            (0x100 as std::ffi::c_int <= r && r <= 0xd7ff as std::ffi::c_int
                || 0xe000 as std::ffi::c_int <= r && r <= 0xfffd as std::ffi::c_int
                || 0x10000 as std::ffi::c_int <= r && r <= 0x10ffff as std::ffi::c_int)
                as std::ffi::c_int
        } == 0)
        {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                (*(*ctxt).input).line += 1;
                (*(*ctxt).input).line;
                (*(*ctxt).input).col = 1 as std::ffi::c_int;
            } else {
                (*(*ctxt).input).col += 1;
                (*(*ctxt).input).col;
            }
            (*ctxt).token = 0 as std::ffi::c_int;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(rl as isize);
            (*ctxt).nbChars += 1;
            (*ctxt).nbChars;
            cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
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
                if len + 5 as std::ffi::c_int >= size {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    size *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buf as *mut std::ffi::c_void,
                        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                        htmlErrMemory(
                            ctxt as xmlParserCtxtPtr,
                            b"growing buffer failed\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        (*ctxt).instate = state;
                        return;
                    }
                    buf = tmp;
                }
                if ql == 1 as std::ffi::c_int {
                    let fresh40 = len;
                    len = len + 1;
                    *buf.offset(fresh40 as isize) = q as xmlChar;
                } else {
                    len += xmlCopyChar(ql, &mut *buf.offset(len as isize), q);
                }
                q = r;
                ql = rl;
                r = cur;
                rl = l;
                if *(*(*ctxt).input).cur as std::ffi::c_int == '\n' as i32 {
                    (*(*ctxt).input).line += 1;
                    (*(*ctxt).input).line;
                    (*(*ctxt).input).col = 1 as std::ffi::c_int;
                } else {
                    (*(*ctxt).input).col += 1;
                    (*(*ctxt).input).col;
                }
                (*ctxt).token = 0 as std::ffi::c_int;
                (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(l as isize);
                (*ctxt).nbChars += 1;
                (*ctxt).nbChars;
                cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
                if cur == 0 as std::ffi::c_int {
                    if ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long
                        > (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < (2 as std::ffi::c_int * 250 as std::ffi::c_int) as std::ffi::c_long
                    {
                        xmlParserInputShrink((*ctxt).input);
                    }
                    if (*ctxt).progressive == 0 as std::ffi::c_int
                        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                            as std::ffi::c_long)
                            < 250 as std::ffi::c_long
                    {
                        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                    }
                    cur = htmlCurrentChar(ctxt as xmlParserCtxtPtr, &mut l);
                }
            }
            *buf.offset(len as isize) = 0 as xmlChar;
            if if cur < 0x100 as std::ffi::c_int {
                (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                    || cur == 0xd as std::ffi::c_int
                    || 0x20 as std::ffi::c_int <= cur) as std::ffi::c_int
            } else {
                (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                    || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                    || 0x10000 as std::ffi::c_int <= cur && cur <= 0x10ffff as std::ffi::c_int)
                    as std::ffi::c_int
            } != 0
            {
                xmlNextChar(ctxt as xmlParserCtxtPtr);
                if !((*ctxt).sax).is_null()
                    && ((*(*ctxt).sax).comment).is_some()
                    && (*ctxt).disableSAX == 0
                {
                    ((*(*ctxt).sax).comment).expect("non-null function pointer")(
                        (*ctxt).userData,
                        buf,
                    );
                }
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                (*ctxt).instate = state;
                return;
            }
        }
    }
    htmlParseErr(
        ctxt as xmlParserCtxtPtr,
        XML_ERR_COMMENT_NOT_FINISHED,
        b"Comment not terminated \n<!--%.50s\n\0" as *const u8 as *const std::ffi::c_char,
        buf,
        0 as *const xmlChar,
    );
    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "3385:1"]
pub unsafe extern "C" fn htmlParseCharRef(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut val: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseCharRef: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '#' as i32
        && (*((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
            == 'x' as i32
            || *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'X' as i32)
    {
        (*ctxt).nbChars += 3 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 3 as std::ffi::c_int;
        while *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
            if *(*(*ctxt).input).cur as std::ffi::c_int >= '0' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= '9' as i32
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - '0' as i32);
            } else if *(*(*ctxt).input).cur as std::ffi::c_int >= 'a' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 'f' as i32
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - 'a' as i32)
                    + 10 as std::ffi::c_int;
            } else if *(*(*ctxt).input).cur as std::ffi::c_int >= 'A' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 'F' as i32
            {
                val = val * 16 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - 'A' as i32)
                    + 10 as std::ffi::c_int;
            } else {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_INVALID_HEX_CHARREF,
                    b"htmlParseCharRef: missing semicolon\n\0" as *const u8
                        as *const std::ffi::c_char,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
                break;
            }
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ';' as i32 {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '#' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        while *(*(*ctxt).input).cur as std::ffi::c_int != ';' as i32 {
            if *(*(*ctxt).input).cur as std::ffi::c_int >= '0' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int <= '9' as i32
            {
                val = val * 10 as std::ffi::c_int
                    + (*(*(*ctxt).input).cur as std::ffi::c_int - '0' as i32);
                xmlNextChar(ctxt as xmlParserCtxtPtr);
            } else {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_INVALID_DEC_CHARREF,
                    b"htmlParseCharRef: missing semicolon\n\0" as *const u8
                        as *const std::ffi::c_char,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
                break;
            }
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == ';' as i32 {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INVALID_CHARREF,
            b"htmlParseCharRef: invalid value\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    if if val < 0x100 as std::ffi::c_int {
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
        htmlParseErrInt(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INVALID_CHAR,
            b"htmlParseCharRef: invalid xmlChar value %d\n\0" as *const u8
                as *const std::ffi::c_char,
            val,
        );
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3458:1"]
unsafe extern "C" fn htmlParseDocTypeDecl(mut ctxt: htmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut ExternalID: *mut xmlChar = 0 as *mut xmlChar;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    (*ctxt).nbChars += 9 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(9 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 9 as std::ffi::c_int;
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    name = htmlParseName(ctxt);
    if name.is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_NAME_REQUIRED,
            b"htmlParseDocTypeDecl : no DOCTYPE name !\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    URI = htmlParseExternalID(ctxt, &mut ExternalID);
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    if *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32 {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_DOCTYPE_NOT_FINISHED,
            b"DOCTYPE improperly terminated\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    xmlNextChar(ctxt as xmlParserCtxtPtr);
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
    if !URI.is_null() {
        xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
    }
    if !ExternalID.is_null() {
        xmlFree.expect("non-null function pointer")(ExternalID as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "3537:1"]
unsafe extern "C" fn htmlParseAttribute(
    mut ctxt: htmlParserCtxtPtr,
    mut value: *mut *mut xmlChar,
) -> *const xmlChar {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    *value = 0 as *mut xmlChar;
    name = htmlParseHTMLName(ctxt);
    if name.is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_NAME_REQUIRED,
            b"error parsing attribute name\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as *const xmlChar;
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    if *(*(*ctxt).input).cur as std::ffi::c_int == '=' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
        val = htmlParseAttValue(ctxt);
    }
    *value = val;
    return name;
}
#[c2rust::src_loc = "3574:1"]
unsafe extern "C" fn htmlCheckEncodingDirect(
    mut ctxt: htmlParserCtxtPtr,
    mut encoding: *const xmlChar,
) {
    if ctxt.is_null()
        || encoding.is_null()
        || (*ctxt).options & HTML_PARSE_IGNORE_ENC as std::ffi::c_int != 0
    {
        return;
    }
    if !((*(*ctxt).input).encoding).is_null() {
        return;
    }
    if !encoding.is_null() {
        let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
        let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        while *encoding as std::ffi::c_int == ' ' as i32
            || *encoding as std::ffi::c_int == '\t' as i32
        {
            encoding = encoding.offset(1);
            encoding;
        }
        if !((*(*ctxt).input).encoding).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*(*ctxt).input).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*(*ctxt).input).encoding = xmlStrdup(encoding);
        enc = xmlParseCharEncoding(encoding as *const std::ffi::c_char);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_ERROR as std::ffi::c_int {
            if (enc as std::ffi::c_int == XML_CHAR_ENCODING_UTF16LE as std::ffi::c_int
                || enc as std::ffi::c_int == XML_CHAR_ENCODING_UTF16BE as std::ffi::c_int
                || enc as std::ffi::c_int == XML_CHAR_ENCODING_UCS4LE as std::ffi::c_int
                || enc as std::ffi::c_int == XML_CHAR_ENCODING_UCS4BE as std::ffi::c_int)
                && !((*(*ctxt).input).buf).is_null()
                && ((*(*(*ctxt).input).buf).encoder).is_null()
            {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_INVALID_ENCODING,
                    b"htmlCheckEncoding: wrong encoding meta\n\0" as *const u8
                        as *const std::ffi::c_char,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
            } else {
                xmlSwitchEncoding(ctxt as xmlParserCtxtPtr, enc);
            }
            (*ctxt).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
        } else {
            handler = xmlFindCharEncodingHandler(encoding as *const std::ffi::c_char);
            if !handler.is_null() {
                xmlSwitchToEncoding(ctxt as xmlParserCtxtPtr, handler);
                (*ctxt).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
            } else {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_UNSUPPORTED_ENCODING,
                    b"htmlCheckEncoding: unknown encoding %s\n\0" as *const u8
                        as *const std::ffi::c_char,
                    encoding,
                    0 as *const xmlChar,
                );
            }
        }
        if !((*(*ctxt).input).buf).is_null()
            && !((*(*(*ctxt).input).buf).encoder).is_null()
            && !((*(*(*ctxt).input).buf).raw).is_null()
            && !((*(*(*ctxt).input).buf).buffer).is_null()
        {
            let mut nbchars: std::ffi::c_int = 0;
            let mut processed: std::ffi::c_int = 0;
            processed = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_int;
            xmlBufShrink((*(*(*ctxt).input).buf).buffer, processed as size_t);
            nbchars = xmlCharEncInput((*(*ctxt).input).buf, 1 as std::ffi::c_int);
            xmlBufResetInput((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
            if nbchars < 0 as std::ffi::c_int {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_INVALID_ENCODING,
                    b"htmlCheckEncoding: encoder error\n\0" as *const u8 as *const std::ffi::c_char,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
            }
        }
    }
}
#[c2rust::src_loc = "3661:1"]
unsafe extern "C" fn htmlCheckEncoding(mut ctxt: htmlParserCtxtPtr, mut attvalue: *const xmlChar) {
    let mut encoding: *const xmlChar = 0 as *const xmlChar;
    if attvalue.is_null() {
        return;
    }
    encoding = xmlStrcasestr(
        attvalue,
        b"charset\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if !encoding.is_null() {
        encoding = encoding.offset(7 as std::ffi::c_int as isize);
    }
    if !encoding.is_null()
        && (*encoding as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *encoding as std::ffi::c_int
                && *encoding as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *encoding as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        encoding = xmlStrcasestr(
            attvalue,
            b"=\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
    }
    if !encoding.is_null() && *encoding as std::ffi::c_int == '=' as i32 {
        encoding = encoding.offset(1);
        encoding;
        htmlCheckEncodingDirect(ctxt, encoding);
    }
}
#[c2rust::src_loc = "3690:1"]
unsafe extern "C" fn htmlCheckMeta(mut ctxt: htmlParserCtxtPtr, mut atts: *mut *const xmlChar) {
    let mut i: std::ffi::c_int = 0;
    let mut att: *const xmlChar = 0 as *const xmlChar;
    let mut value: *const xmlChar = 0 as *const xmlChar;
    let mut http: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut content: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() || atts.is_null() {
        return;
    }
    i = 0 as std::ffi::c_int;
    let fresh41 = i;
    i = i + 1;
    att = *atts.offset(fresh41 as isize);
    while !att.is_null() {
        let fresh42 = i;
        i = i + 1;
        value = *atts.offset(fresh42 as isize);
        if !value.is_null()
            && xmlStrcasecmp(
                att,
                b"http-equiv\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
            && xmlStrcasecmp(
                value,
                b"Content-Type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            http = 1 as std::ffi::c_int;
        } else if !value.is_null()
            && xmlStrcasecmp(
                att,
                b"charset\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            htmlCheckEncodingDirect(ctxt, value);
        } else if !value.is_null()
            && xmlStrcasecmp(
                att,
                b"content\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            content = value;
        }
        let fresh43 = i;
        i = i + 1;
        att = *atts.offset(fresh43 as isize);
    }
    if http != 0 && !content.is_null() {
        htmlCheckEncoding(ctxt, content);
    }
}
#[c2rust::src_loc = "3738:1"]
unsafe extern "C" fn htmlParseStartTag(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut attname: *const xmlChar = 0 as *const xmlChar;
    let mut attvalue: *mut xmlChar = 0 as *mut xmlChar;
    let mut atts: *mut *const xmlChar = 0 as *mut *const xmlChar;
    let mut nbatts: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut maxatts: std::ffi::c_int = 0;
    let mut meta: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut discardtag: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseStartTag: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32 {
        return -(1 as std::ffi::c_int);
    }
    xmlNextChar(ctxt as xmlParserCtxtPtr);
    atts = (*ctxt).atts;
    maxatts = (*ctxt).maxatts;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    name = htmlParseHTMLName(ctxt);
    if name.is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_NAME_REQUIRED,
            b"htmlParseStartTag: invalid element name\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        if (*ctxt).recovery != 0
            && (*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                    && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                || *(*(*ctxt).input).cur as std::ffi::c_int == '=' as i32
                || *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32
                || *(*(*ctxt).input).cur as std::ffi::c_int >= '0' as i32
                    && *(*(*ctxt).input).cur as std::ffi::c_int <= '9' as i32)
        {
            htmlParseCharDataInternal(ctxt, '<' as i32);
            return -(1 as std::ffi::c_int);
        }
        while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
            && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
            && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        return -(1 as std::ffi::c_int);
    }
    if xmlStrEqual(
        name,
        b"meta\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        meta = 1 as std::ffi::c_int;
    }
    htmlAutoClose(ctxt, name);
    htmlCheckImplied(ctxt, name);
    if (*ctxt).nameNr > 0 as std::ffi::c_int
        && xmlStrEqual(
            name,
            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_HTML_STRUCURE_ERROR,
            b"htmlParseStartTag: misplaced <html> tag\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
        discardtag = 1 as std::ffi::c_int;
        (*ctxt).depth += 1;
        (*ctxt).depth;
    }
    if (*ctxt).nameNr != 1 as std::ffi::c_int
        && xmlStrEqual(
            name,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_HTML_STRUCURE_ERROR,
            b"htmlParseStartTag: misplaced <head> tag\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
        discardtag = 1 as std::ffi::c_int;
        (*ctxt).depth += 1;
        (*ctxt).depth;
    }
    if xmlStrEqual(
        name,
        b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        let mut indx: std::ffi::c_int = 0;
        indx = 0 as std::ffi::c_int;
        while indx < (*ctxt).nameNr {
            if xmlStrEqual(
                *((*ctxt).nameTab).offset(indx as isize),
                b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_HTML_STRUCURE_ERROR,
                    b"htmlParseStartTag: misplaced <body> tag\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    0 as *const xmlChar,
                );
                discardtag = 1 as std::ffi::c_int;
                (*ctxt).depth += 1;
                (*ctxt).depth;
            }
            indx += 1;
            indx;
        }
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
        && (*(*(*ctxt).input).cur as std::ffi::c_int != '/' as i32
            || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                != '>' as i32)
    {
        let mut cons: std::ffi::c_long = (*ctxt).nbChars;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        attname = htmlParseAttribute(ctxt, &mut attvalue);
        if !attname.is_null() {
            i = 0 as std::ffi::c_int;
            loop {
                if !(i < nbatts) {
                    current_block = 13619784596304402172;
                    break;
                }
                if xmlStrEqual(*atts.offset(i as isize), attname) != 0 {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_ATTRIBUTE_REDEFINED,
                        b"Attribute %s redefined\n\0" as *const u8 as *const std::ffi::c_char,
                        attname,
                        0 as *const xmlChar,
                    );
                    if !attvalue.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            attvalue as *mut std::ffi::c_void,
                        );
                    }
                    current_block = 1095358667204593332;
                    break;
                } else {
                    i += 2 as std::ffi::c_int;
                }
            }
            match current_block {
                1095358667204593332 => {}
                _ => {
                    if atts.is_null() {
                        maxatts = 22 as std::ffi::c_int;
                        atts = xmlMalloc.expect("non-null function pointer")(
                            (maxatts as size_t)
                                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
                        ) as *mut *const xmlChar;
                        if atts.is_null() {
                            htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
                            if !attvalue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    attvalue as *mut std::ffi::c_void,
                                );
                            }
                            current_block = 1095358667204593332;
                        } else {
                            (*ctxt).atts = atts;
                            (*ctxt).maxatts = maxatts;
                            current_block = 981995395831942902;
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
                            htmlErrMemory(ctxt as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
                            if !attvalue.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    attvalue as *mut std::ffi::c_void,
                                );
                            }
                            current_block = 1095358667204593332;
                        } else {
                            atts = n;
                            (*ctxt).atts = atts;
                            (*ctxt).maxatts = maxatts;
                            current_block = 981995395831942902;
                        }
                    } else {
                        current_block = 981995395831942902;
                    }
                    match current_block {
                        1095358667204593332 => {}
                        _ => {
                            let fresh44 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh45 = *atts.offset(fresh44 as isize);
                            *fresh45 = attname;
                            let fresh46 = nbatts;
                            nbatts = nbatts + 1;
                            let ref mut fresh47 = *atts.offset(fresh46 as isize);
                            *fresh47 = attvalue;
                            let ref mut fresh48 = *atts.offset(nbatts as isize);
                            *fresh48 = 0 as *const xmlChar;
                            let ref mut fresh49 =
                                *atts.offset((nbatts + 1 as std::ffi::c_int) as isize);
                            *fresh49 = 0 as *const xmlChar;
                        }
                    }
                }
            }
        } else {
            if !attvalue.is_null() {
                xmlFree.expect("non-null function pointer")(attvalue as *mut std::ffi::c_void);
            }
            while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
                && !(*(*(*ctxt).input).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
                && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
                && (*(*(*ctxt).input).cur as std::ffi::c_int != '/' as i32
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        != '>' as i32)
            {
                xmlNextChar(ctxt as xmlParserCtxtPtr);
            }
        }
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
        if !(cons == (*ctxt).nbChars) {
            continue;
        }
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseStartTag: problem parsing attributes\n\0" as *const u8
                as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        break;
    }
    if meta != 0 && nbatts != 0 as std::ffi::c_int {
        htmlCheckMeta(ctxt, atts);
    }
    if discardtag == 0 {
        htmlnamePush(ctxt, name);
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).startElement).is_some() {
            if nbatts != 0 as std::ffi::c_int {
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
    return discardtag;
}
#[c2rust::src_loc = "3957:1"]
unsafe extern "C" fn htmlParseEndTag(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut oldname: *const xmlChar = 0 as *const xmlChar;
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '<' as i32
        || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            != '/' as i32
    {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_LTSLASH_REQUIRED,
            b"htmlParseEndTag: '</' not found\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    (*ctxt).nbChars += 2 as std::ffi::c_long;
    (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
    (*(*ctxt).input).col += 2 as std::ffi::c_int;
    name = htmlParseHTMLName(ctxt);
    if name.is_null() {
        return 0 as std::ffi::c_int;
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
        || *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
    {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_GT_REQUIRED,
            b"End tag : expected '>'\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        if (*ctxt).recovery != 0 {
            while *(*(*ctxt).input).cur as std::ffi::c_int != '\0' as i32
                && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
            {
                xmlNextChar(ctxt as xmlParserCtxtPtr);
            }
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
    } else {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
    }
    if (*ctxt).depth > 0 as std::ffi::c_int
        && (xmlStrEqual(
            name,
            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
            || xmlStrEqual(
                name,
                b"body\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            || xmlStrEqual(
                name,
                b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0)
    {
        (*ctxt).depth -= 1;
        (*ctxt).depth;
        return 0 as std::ffi::c_int;
    }
    i = (*ctxt).nameNr - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        if xmlStrEqual(name, *((*ctxt).nameTab).offset(i as isize)) != 0 {
            break;
        }
        i -= 1;
        i;
    }
    if i < 0 as std::ffi::c_int {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_TAG_NAME_MISMATCH,
            b"Unexpected end tag : %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
        return 0 as std::ffi::c_int;
    }
    htmlAutoCloseOnClose(ctxt, name);
    if xmlStrEqual(name, (*ctxt).name) == 0 {
        if !((*ctxt).name).is_null() && xmlStrEqual((*ctxt).name, name) == 0 {
            htmlParseErr(
                ctxt as xmlParserCtxtPtr,
                XML_ERR_TAG_NAME_MISMATCH,
                b"Opening and ending tag mismatch: %s and %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
                (*ctxt).name,
            );
        }
    }
    oldname = (*ctxt).name;
    if !oldname.is_null() && xmlStrEqual(oldname, name) != 0 {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        htmlNodeInfoPop(ctxt);
        htmlnamePop(ctxt);
        ret = 1 as std::ffi::c_int;
    } else {
        ret = 0 as std::ffi::c_int;
    }
    return ret;
}
#[c2rust::src_loc = "4065:1"]
unsafe extern "C" fn htmlParseReference(mut ctxt: htmlParserCtxtPtr) {
    let mut ent: *const htmlEntityDesc = 0 as *const htmlEntityDesc;
    let mut out: [xmlChar; 6] = [0; 6];
    let mut name: *const xmlChar = 0 as *const xmlChar;
    if *(*(*ctxt).input).cur as std::ffi::c_int != '&' as i32 {
        return;
    }
    if *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
        == '#' as i32
    {
        let mut c: std::ffi::c_uint = 0;
        let mut bits: std::ffi::c_int = 0;
        let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
        c = htmlParseCharRef(ctxt) as std::ffi::c_uint;
        if c == 0 as std::ffi::c_uint {
            return;
        }
        if c < 0x80 as std::ffi::c_uint {
            let fresh50 = i;
            i = i + 1;
            out[fresh50 as usize] = c as xmlChar;
            bits = -(6 as std::ffi::c_int);
        } else if c < 0x800 as std::ffi::c_uint {
            let fresh51 = i;
            i = i + 1;
            out[fresh51 as usize] = (c >> 6 as std::ffi::c_int & 0x1f as std::ffi::c_uint
                | 0xc0 as std::ffi::c_uint) as xmlChar;
            bits = 0 as std::ffi::c_int;
        } else if c < 0x10000 as std::ffi::c_uint {
            let fresh52 = i;
            i = i + 1;
            out[fresh52 as usize] = (c >> 12 as std::ffi::c_int & 0xf as std::ffi::c_uint
                | 0xe0 as std::ffi::c_uint) as xmlChar;
            bits = 6 as std::ffi::c_int;
        } else {
            let fresh53 = i;
            i = i + 1;
            out[fresh53 as usize] = (c >> 18 as std::ffi::c_int & 0x7 as std::ffi::c_uint
                | 0xf0 as std::ffi::c_uint) as xmlChar;
            bits = 12 as std::ffi::c_int;
        }
        while bits >= 0 as std::ffi::c_int {
            let fresh54 = i;
            i = i + 1;
            out[fresh54 as usize] =
                (c >> bits & 0x3f as std::ffi::c_uint | 0x80 as std::ffi::c_uint) as xmlChar;
            bits -= 6 as std::ffi::c_int;
        }
        out[i as usize] = 0 as xmlChar;
        htmlCheckParagraph(ctxt);
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some() {
            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                (*ctxt).userData,
                out.as_mut_ptr(),
                i,
            );
        }
    } else {
        ent = htmlParseEntityRef(ctxt, &mut name);
        if name.is_null() {
            htmlCheckParagraph(ctxt);
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some() {
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    b"&\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    1 as std::ffi::c_int,
                );
            }
            return;
        }
        if ent.is_null() || !((*ent).value > 0 as std::ffi::c_uint) {
            htmlCheckParagraph(ctxt);
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some() {
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    b"&\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    1 as std::ffi::c_int,
                );
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    name,
                    xmlStrlen(name),
                );
            }
        } else {
            let mut c_0: std::ffi::c_uint = 0;
            let mut bits_0: std::ffi::c_int = 0;
            let mut i_0: std::ffi::c_int = 0 as std::ffi::c_int;
            c_0 = (*ent).value;
            if c_0 < 0x80 as std::ffi::c_uint {
                let fresh55 = i_0;
                i_0 = i_0 + 1;
                out[fresh55 as usize] = c_0 as xmlChar;
                bits_0 = -(6 as std::ffi::c_int);
            } else if c_0 < 0x800 as std::ffi::c_uint {
                let fresh56 = i_0;
                i_0 = i_0 + 1;
                out[fresh56 as usize] = (c_0 >> 6 as std::ffi::c_int & 0x1f as std::ffi::c_uint
                    | 0xc0 as std::ffi::c_uint) as xmlChar;
                bits_0 = 0 as std::ffi::c_int;
            } else if c_0 < 0x10000 as std::ffi::c_uint {
                let fresh57 = i_0;
                i_0 = i_0 + 1;
                out[fresh57 as usize] = (c_0 >> 12 as std::ffi::c_int & 0xf as std::ffi::c_uint
                    | 0xe0 as std::ffi::c_uint) as xmlChar;
                bits_0 = 6 as std::ffi::c_int;
            } else {
                let fresh58 = i_0;
                i_0 = i_0 + 1;
                out[fresh58 as usize] = (c_0 >> 18 as std::ffi::c_int & 0x7 as std::ffi::c_uint
                    | 0xf0 as std::ffi::c_uint) as xmlChar;
                bits_0 = 12 as std::ffi::c_int;
            }
            while bits_0 >= 0 as std::ffi::c_int {
                let fresh59 = i_0;
                i_0 = i_0 + 1;
                out[fresh59 as usize] = (c_0 >> bits_0 & 0x3f as std::ffi::c_uint
                    | 0x80 as std::ffi::c_uint) as xmlChar;
                bits_0 -= 6 as std::ffi::c_int;
            }
            out[i_0 as usize] = 0 as xmlChar;
            htmlCheckParagraph(ctxt);
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some() {
                ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                    (*ctxt).userData,
                    out.as_mut_ptr(),
                    i_0,
                );
            }
        }
    };
}
#[c2rust::src_loc = "4142:1"]
unsafe extern "C" fn htmlParseContent(mut ctxt: htmlParserCtxtPtr) {
    let mut currentNode: *mut xmlChar = 0 as *mut xmlChar;
    let mut depth: std::ffi::c_int = 0;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    currentNode = xmlStrdup((*ctxt).name);
    depth = (*ctxt).nameNr;
    loop {
        let mut cons: std::ffi::c_long = (*ctxt).nbChars;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            break;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '/' as i32
        {
            if htmlParseEndTag(ctxt) != 0
                && (!currentNode.is_null() || (*ctxt).nameNr == 0 as std::ffi::c_int)
            {
                if !currentNode.is_null() {
                    xmlFree.expect("non-null function pointer")(
                        currentNode as *mut std::ffi::c_void,
                    );
                }
                return;
            }
        } else {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                && (0x41 as std::ffi::c_int
                    <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        <= 0x5a as std::ffi::c_int
                    || 0x61 as std::ffi::c_int
                        <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            <= 0x7a as std::ffi::c_int
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '_' as i32
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == ':' as i32)
            {
                name = htmlParseHTMLName_nonInvasive(ctxt);
                if name.is_null() {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_NAME_REQUIRED,
                        b"htmlParseStartTag: invalid element name\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
                        && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
                    {
                        xmlNextChar(ctxt as xmlParserCtxtPtr);
                    }
                    if !currentNode.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            currentNode as *mut std::ffi::c_void,
                        );
                    }
                    return;
                }
                if !((*ctxt).name).is_null() {
                    if htmlCheckAutoClose(name, (*ctxt).name) == 1 as std::ffi::c_int {
                        htmlAutoClose(ctxt, name);
                        continue;
                    }
                }
            }
            if (*ctxt).nameNr > 0 as std::ffi::c_int
                && depth >= (*ctxt).nameNr
                && xmlStrEqual(currentNode, (*ctxt).name) == 0
            {
                if !currentNode.is_null() {
                    xmlFree.expect("non-null function pointer")(
                        currentNode as *mut std::ffi::c_void,
                    );
                }
                return;
            }
            if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
                && (xmlStrEqual(
                    currentNode,
                    b"script\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    || xmlStrEqual(
                        currentNode,
                        b"style\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0)
            {
                htmlParseScript(ctxt);
            } else {
                if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '!' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(2 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'D' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(3 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'O' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(4 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'C' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(5 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'T' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(6 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'Y' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(7 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'P' as i32
                    && ({
                        let mut __res: std::ffi::c_int = 0;
                        if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                            > 1 as std::ffi::c_ulong
                        {
                            if 0 != 0 {
                                let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                    .offset(8 as std::ffi::c_int as isize)
                                    as std::ffi::c_int;
                                __res = (if __c < -(128 as std::ffi::c_int)
                                    || __c > 255 as std::ffi::c_int
                                {
                                    __c as __int32_t
                                } else {
                                    *(*__ctype_toupper_loc()).offset(__c as isize)
                                }) as std::ffi::c_int;
                            } else {
                                __res = toupper(
                                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int,
                                );
                            }
                        } else {
                            __res = *(*__ctype_toupper_loc()).offset(
                                *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                    as std::ffi::c_int as isize,
                            ) as std::ffi::c_int;
                        }
                        __res
                    }) == 'E' as i32
                {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_HTML_STRUCURE_ERROR,
                        b"Misplaced DOCTYPE declaration\n\0" as *const u8
                            as *const std::ffi::c_char,
                        b"DOCTYPE\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        0 as *const xmlChar,
                    );
                    htmlParseDocTypeDecl(ctxt);
                }
                if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '!' as i32
                    && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                    && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '-' as i32
                {
                    htmlParseComment(ctxt);
                } else if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '?' as i32
                {
                    htmlParsePI(ctxt);
                } else if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32 {
                    htmlParseElement(ctxt);
                } else if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32 {
                    htmlParseReference(ctxt);
                } else if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    htmlAutoCloseOnEnd(ctxt);
                    break;
                } else {
                    htmlParseCharData(ctxt);
                }
                if cons == (*ctxt).nbChars {
                    if !((*ctxt).node).is_null() {
                        htmlParseErr(
                            ctxt as xmlParserCtxtPtr,
                            XML_ERR_INTERNAL_ERROR,
                            b"detected an error in element content\n\0" as *const u8
                                as *const std::ffi::c_char,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                        );
                    }
                    break;
                }
            }
            if (*ctxt).progressive == 0 as std::ffi::c_int
                && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                    < 250 as std::ffi::c_long
            {
                xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
            }
        }
    }
    if !currentNode.is_null() {
        xmlFree.expect("non-null function pointer")(currentNode as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "4299:1"]
pub unsafe extern "C" fn htmlParseElement(mut ctxt: htmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut currentNode: *mut xmlChar = 0 as *mut xmlChar;
    let mut info: *const htmlElemDesc = 0 as *const htmlElemDesc;
    let mut node_info: htmlParserNodeInfo = _xmlParserNodeInfo {
        node: 0 as *const _xmlNode,
        begin_pos: 0,
        begin_line: 0,
        end_pos: 0,
        end_line: 0,
    };
    let mut failed: std::ffi::c_int = 0;
    let mut depth: std::ffi::c_int = 0;
    let mut oldptr: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseElement: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return;
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if (*ctxt).record_info != 0 {
        node_info.begin_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        node_info.begin_line = (*(*ctxt).input).line as std::ffi::c_ulong;
    }
    failed = htmlParseStartTag(ctxt);
    name = (*ctxt).name;
    if failed == -(1 as std::ffi::c_int) || name.is_null() {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        return;
    }
    info = htmlTagLookup(name);
    if info.is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_HTML_UNKNOWN_TAG,
            b"Tag %s invalid\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '>' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        htmlnamePop(ctxt);
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
    } else {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_GT_REQUIRED,
            b"Couldn't find end of Start Tag %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
        if xmlStrEqual(name, (*ctxt).name) != 0 {
            nodePop(ctxt as xmlParserCtxtPtr);
            htmlnamePop(ctxt);
        }
        if (*ctxt).record_info != 0 {
            node_info.end_pos = ((*(*ctxt).input).consumed)
                .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as std::ffi::c_ulong);
            node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
            node_info.node = (*ctxt).node as *const _xmlNode;
            xmlParserAddNodeInfo(ctxt as xmlParserCtxtPtr, &mut node_info);
        }
        return;
    }
    if !info.is_null() && (*info).empty as std::ffi::c_int != 0 {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        htmlnamePop(ctxt);
        return;
    }
    currentNode = xmlStrdup((*ctxt).name);
    depth = (*ctxt).nameNr;
    while 0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
    {
        oldptr = (*(*ctxt).input).cur;
        htmlParseContent(ctxt);
        if oldptr == (*(*ctxt).input).cur {
            break;
        }
        if (*ctxt).nameNr < depth {
            break;
        }
    }
    if !currentNode.is_null() && (*ctxt).record_info != 0 {
        node_info.end_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
        node_info.node = (*ctxt).node as *const _xmlNode;
        xmlParserAddNodeInfo(ctxt as xmlParserCtxtPtr, &mut node_info);
    }
    if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
    {
        htmlAutoCloseOnEnd(ctxt);
    }
    if !currentNode.is_null() {
        xmlFree.expect("non-null function pointer")(currentNode as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "4420:1"]
unsafe extern "C" fn htmlParserFinishElementParsing(mut ctxt: htmlParserCtxtPtr) {
    if !((*ctxt).node).is_null() && (*ctxt).record_info != 0 {
        (*(*ctxt).nodeInfo).end_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        (*(*ctxt).nodeInfo).end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
        (*(*ctxt).nodeInfo).node = (*ctxt).node as *const _xmlNode;
        xmlParserAddNodeInfo(
            ctxt as xmlParserCtxtPtr,
            (*ctxt).nodeInfo as xmlParserNodeInfoPtr,
        );
        htmlNodeInfoPop(ctxt);
    }
    if !(0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
    {
        htmlAutoCloseOnEnd(ctxt);
    }
}
#[c2rust::src_loc = "4449:1"]
unsafe extern "C" fn htmlParseElementInternal(mut ctxt: htmlParserCtxtPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut info: *const htmlElemDesc = 0 as *const htmlElemDesc;
    let mut node_info: htmlParserNodeInfo = {
        let mut init = _xmlParserNodeInfo {
            node: 0 as *const _xmlNode,
            begin_pos: 0 as std::ffi::c_ulong,
            begin_line: 0 as std::ffi::c_ulong,
            end_pos: 0 as std::ffi::c_ulong,
            end_line: 0 as std::ffi::c_ulong,
        };
        init
    };
    let mut failed: std::ffi::c_int = 0;
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseElementInternal: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return;
    }
    if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
        return;
    }
    if (*ctxt).record_info != 0 {
        node_info.begin_pos = ((*(*ctxt).input).consumed)
            .wrapping_add(((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                as std::ffi::c_long as std::ffi::c_ulong);
        node_info.begin_line = (*(*ctxt).input).line as std::ffi::c_ulong;
    }
    failed = htmlParseStartTag(ctxt);
    name = (*ctxt).name;
    if failed == -(1 as std::ffi::c_int) || name.is_null() {
        if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
            xmlNextChar(ctxt as xmlParserCtxtPtr);
        }
        return;
    }
    info = htmlTagLookup(name);
    if info.is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_HTML_UNKNOWN_TAG,
            b"Tag %s invalid\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '/' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '>' as i32
    {
        (*ctxt).nbChars += 2 as std::ffi::c_long;
        (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize);
        (*(*ctxt).input).col += 2 as std::ffi::c_int;
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        htmlnamePop(ctxt);
        return;
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
        xmlNextChar(ctxt as xmlParserCtxtPtr);
    } else {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_GT_REQUIRED,
            b"Couldn't find end of Start Tag %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            0 as *const xmlChar,
        );
        if xmlStrEqual(name, (*ctxt).name) != 0 {
            nodePop(ctxt as xmlParserCtxtPtr);
            htmlnamePop(ctxt);
        }
        if (*ctxt).record_info != 0 {
            htmlNodeInfoPush(ctxt, &mut node_info);
        }
        htmlParserFinishElementParsing(ctxt);
        return;
    }
    if !info.is_null() && (*info).empty as std::ffi::c_int != 0 {
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some() {
            ((*(*ctxt).sax).endElement).expect("non-null function pointer")((*ctxt).userData, name);
        }
        htmlnamePop(ctxt);
        return;
    }
    if (*ctxt).record_info != 0 {
        htmlNodeInfoPush(ctxt, &mut node_info);
    }
}
#[c2rust::src_loc = "4542:1"]
unsafe extern "C" fn htmlParseContentInternal(mut ctxt: htmlParserCtxtPtr) {
    let mut currentNode: *mut xmlChar = 0 as *mut xmlChar;
    let mut depth: std::ffi::c_int = 0;
    let mut name: *const xmlChar = 0 as *const xmlChar;
    currentNode = xmlStrdup((*ctxt).name);
    depth = (*ctxt).nameNr;
    loop {
        let mut cons: std::ffi::c_long = (*ctxt).nbChars;
        if (*ctxt).progressive == 0 as std::ffi::c_int
            && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
                < 250 as std::ffi::c_long
        {
            xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
        }
        if (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            break;
        }
        if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '/' as i32
        {
            if htmlParseEndTag(ctxt) != 0
                && (!currentNode.is_null() || (*ctxt).nameNr == 0 as std::ffi::c_int)
            {
                if !currentNode.is_null() {
                    xmlFree.expect("non-null function pointer")(
                        currentNode as *mut std::ffi::c_void,
                    );
                }
                currentNode = xmlStrdup((*ctxt).name);
                depth = (*ctxt).nameNr;
            }
        } else {
            if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                && (0x41 as std::ffi::c_int
                    <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                    && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        <= 0x5a as std::ffi::c_int
                    || 0x61 as std::ffi::c_int
                        <= *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            <= 0x7a as std::ffi::c_int
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == '_' as i32
                    || *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == ':' as i32)
            {
                name = htmlParseHTMLName_nonInvasive(ctxt);
                if name.is_null() {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_NAME_REQUIRED,
                        b"htmlParseStartTag: invalid element name\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    while (0x9 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int
                        && *(*(*ctxt).input).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *(*(*ctxt).input).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= *(*(*ctxt).input).cur as std::ffi::c_int)
                        && *(*(*ctxt).input).cur as std::ffi::c_int != '>' as i32
                    {
                        xmlNextChar(ctxt as xmlParserCtxtPtr);
                    }
                    htmlParserFinishElementParsing(ctxt);
                    if !currentNode.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            currentNode as *mut std::ffi::c_void,
                        );
                    }
                    currentNode = xmlStrdup((*ctxt).name);
                    depth = (*ctxt).nameNr;
                    continue;
                } else if !((*ctxt).name).is_null() {
                    if htmlCheckAutoClose(name, (*ctxt).name) == 1 as std::ffi::c_int {
                        htmlAutoClose(ctxt, name);
                        continue;
                    }
                }
            }
            if (*ctxt).nameNr > 0 as std::ffi::c_int
                && depth >= (*ctxt).nameNr
                && xmlStrEqual(currentNode, (*ctxt).name) == 0
            {
                htmlParserFinishElementParsing(ctxt);
                if !currentNode.is_null() {
                    xmlFree.expect("non-null function pointer")(
                        currentNode as *mut std::ffi::c_void,
                    );
                }
                currentNode = xmlStrdup((*ctxt).name);
                depth = (*ctxt).nameNr;
            } else {
                if *(*(*ctxt).input).cur as std::ffi::c_int != 0 as std::ffi::c_int
                    && (xmlStrEqual(
                        currentNode,
                        b"script\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                        || xmlStrEqual(
                            currentNode,
                            b"style\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0)
                {
                    htmlParseScript(ctxt);
                } else {
                    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '!' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(2 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'D' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(3 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'O' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(4 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'C' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(5 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'T' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(6 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'Y' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(7 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'P' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(8 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'E' as i32
                    {
                        htmlParseErr(
                            ctxt as xmlParserCtxtPtr,
                            XML_HTML_STRUCURE_ERROR,
                            b"Misplaced DOCTYPE declaration\n\0" as *const u8
                                as *const std::ffi::c_char,
                            b"DOCTYPE\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            0 as *const xmlChar,
                        );
                        htmlParseDocTypeDecl(ctxt);
                    }
                    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '!' as i32
                        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '-' as i32
                        && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '-' as i32
                    {
                        htmlParseComment(ctxt);
                    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
                        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize)
                            as std::ffi::c_int
                            == '?' as i32
                    {
                        htmlParsePI(ctxt);
                    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32 {
                        htmlParseElementInternal(ctxt);
                        if !currentNode.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                currentNode as *mut std::ffi::c_void,
                            );
                        }
                        currentNode = xmlStrdup((*ctxt).name);
                        depth = (*ctxt).nameNr;
                    } else if *(*(*ctxt).input).cur as std::ffi::c_int == '&' as i32 {
                        htmlParseReference(ctxt);
                    } else if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
                        htmlAutoCloseOnEnd(ctxt);
                        break;
                    } else {
                        htmlParseCharData(ctxt);
                    }
                    if cons == (*ctxt).nbChars {
                        if !((*ctxt).node).is_null() {
                            htmlParseErr(
                                ctxt as xmlParserCtxtPtr,
                                XML_ERR_INTERNAL_ERROR,
                                b"detected an error in element content\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                0 as *const xmlChar,
                                0 as *const xmlChar,
                            );
                        }
                        break;
                    }
                }
                if (*ctxt).progressive == 0 as std::ffi::c_int
                    && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur)
                        as std::ffi::c_long)
                        < 250 as std::ffi::c_long
                {
                    xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
                }
            }
        }
    }
    if !currentNode.is_null() {
        xmlFree.expect("non-null function pointer")(currentNode as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "4709:1"]
pub unsafe extern "C" fn __htmlParseContent(mut ctxt: *mut std::ffi::c_void) {
    if !ctxt.is_null() {
        htmlParseContentInternal(ctxt as htmlParserCtxtPtr);
    }
}
#[no_mangle]
#[c2rust::src_loc = "4726:1"]
pub unsafe extern "C" fn htmlParseDocument(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut start: [xmlChar; 4] = [0; 4];
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    xmlInitParser();
    htmlDefaultSAXHandlerInit();
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseDocument: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return XML_ERR_INTERNAL_ERROR as std::ffi::c_int;
    }
    (*ctxt).html = 1 as std::ffi::c_int;
    (*ctxt).linenumbers = 1 as std::ffi::c_int;
    if (*ctxt).progressive == 0 as std::ffi::c_int
        && (((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long)
            < 250 as std::ffi::c_long
    {
        xmlParserInputGrow((*ctxt).input, 250 as std::ffi::c_int);
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some() {
        ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
            (*ctxt).userData,
            __xmlDefaultSAXLocator(),
        );
    }
    if ((*ctxt).encoding).is_null()
        && ((*(*ctxt).input).end).offset_from((*(*ctxt).input).cur) as std::ffi::c_long
            >= 4 as std::ffi::c_long
    {
        start[0 as std::ffi::c_int as usize] = (if (*ctxt).token != 0 {
            -(1 as std::ffi::c_int)
        } else {
            *(*(*ctxt).input).cur as std::ffi::c_int
        }) as xmlChar;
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
            xmlSwitchEncoding(ctxt as xmlParserCtxtPtr, enc);
        }
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_DOCUMENT_EMPTY,
            b"Document is empty\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
    }
    if !((*ctxt).sax).is_null()
        && ((*(*ctxt).sax).startDocument).is_some()
        && (*ctxt).disableSAX == 0
    {
        ((*(*ctxt).sax).startDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    while *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
            == '-' as i32
        && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
            == '-' as i32
        || *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '?' as i32
    {
        htmlParseComment(ctxt);
        htmlParsePI(ctxt);
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    }
    if *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '!' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(2 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'D' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(3 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'O' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(4 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'C' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(5 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'T' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(6 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'Y' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(7 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'P' as i32
        && ({
            let mut __res: std::ffi::c_int = 0;
            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                if 0 != 0 {
                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                        .offset(8 as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                    __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int {
                        __c as __int32_t
                    } else {
                        *(*__ctype_toupper_loc()).offset(__c as isize)
                    }) as std::ffi::c_int;
                } else {
                    __res = toupper(
                        *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                            as std::ffi::c_int,
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(
                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize) as std::ffi::c_int
                        as isize,
                ) as std::ffi::c_int;
            }
            __res
        }) == 'E' as i32
    {
        htmlParseDocTypeDecl(ctxt);
    }
    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    while *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
        && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            == '!' as i32
        && *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
            == '-' as i32
        && *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
            == '-' as i32
        || *(*(*ctxt).input).cur as std::ffi::c_int == '<' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '?' as i32
    {
        htmlParseComment(ctxt);
        htmlParsePI(ctxt);
        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
    }
    htmlParseContentInternal(ctxt);
    if *(*(*ctxt).input).cur as std::ffi::c_int == 0 as std::ffi::c_int {
        htmlAutoCloseOnEnd(ctxt);
    }
    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
        ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
    }
    if (*ctxt).options & HTML_PARSE_NODEFDTD as std::ffi::c_int == 0 && !((*ctxt).myDoc).is_null() {
        dtd = xmlGetIntSubset((*ctxt).myDoc as *const xmlDoc);
        if dtd.is_null() {
            (*(*ctxt).myDoc).intSubset = xmlCreateIntSubset(
                (*ctxt).myDoc,
                b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                b"-//W3C//DTD HTML 4.0 Transitional//EN\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
                b"http://www.w3.org/TR/REC-html40/loose.dtd\0" as *const u8
                    as *const std::ffi::c_char as *mut xmlChar,
            ) as *mut _xmlDtd;
        }
    }
    if (*ctxt).wellFormed == 0 {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4862:1"]
unsafe extern "C" fn htmlInitParserCtxt(mut ctxt: htmlParserCtxtPtr) -> std::ffi::c_int {
    let mut sax: *mut htmlSAXHandler = 0 as *mut htmlSAXHandler;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    memset(
        ctxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<htmlParserCtxt>() as size_t,
    );
    (*ctxt).dict = xmlDictCreate();
    if ((*ctxt).dict).is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"htmlInitParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    sax = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<htmlSAXHandler>() as size_t
    ) as *mut htmlSAXHandler;
    if sax.is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"htmlInitParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    } else {
        memset(
            sax as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<htmlSAXHandler>() as size_t,
        );
    }
    (*ctxt).inputTab = xmlMalloc.expect("non-null function pointer")(
        (5 as size_t).wrapping_mul(::core::mem::size_of::<htmlParserInputPtr>() as size_t),
    ) as *mut htmlParserInputPtr as *mut xmlParserInputPtr;
    if ((*ctxt).inputTab).is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"htmlInitParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        (*ctxt).inputNr = 0 as std::ffi::c_int;
        (*ctxt).inputMax = 0 as std::ffi::c_int;
        (*ctxt).input = 0 as xmlParserInputPtr;
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).inputNr = 0 as std::ffi::c_int;
    (*ctxt).inputMax = 5 as std::ffi::c_int;
    (*ctxt).input = 0 as xmlParserInputPtr;
    (*ctxt).version = 0 as *const xmlChar;
    (*ctxt).encoding = 0 as *const xmlChar;
    (*ctxt).standalone = -(1 as std::ffi::c_int);
    (*ctxt).instate = XML_PARSER_START;
    (*ctxt).nodeTab = xmlMalloc.expect("non-null function pointer")(
        (10 as size_t).wrapping_mul(::core::mem::size_of::<htmlNodePtr>() as size_t),
    ) as *mut htmlNodePtr as *mut xmlNodePtr;
    if ((*ctxt).nodeTab).is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"htmlInitParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        (*ctxt).nodeNr = 0 as std::ffi::c_int;
        (*ctxt).nodeMax = 0 as std::ffi::c_int;
        (*ctxt).node = 0 as xmlNodePtr;
        (*ctxt).inputNr = 0 as std::ffi::c_int;
        (*ctxt).inputMax = 0 as std::ffi::c_int;
        (*ctxt).input = 0 as xmlParserInputPtr;
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).nodeNr = 0 as std::ffi::c_int;
    (*ctxt).nodeMax = 10 as std::ffi::c_int;
    (*ctxt).node = 0 as xmlNodePtr;
    (*ctxt).nameTab = xmlMalloc.expect("non-null function pointer")(
        (10 as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    ) as *mut *const xmlChar;
    if ((*ctxt).nameTab).is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"htmlInitParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        (*ctxt).nameNr = 0 as std::ffi::c_int;
        (*ctxt).nameMax = 0 as std::ffi::c_int;
        (*ctxt).name = 0 as *const xmlChar;
        (*ctxt).nodeNr = 0 as std::ffi::c_int;
        (*ctxt).nodeMax = 0 as std::ffi::c_int;
        (*ctxt).node = 0 as xmlNodePtr;
        (*ctxt).inputNr = 0 as std::ffi::c_int;
        (*ctxt).inputMax = 0 as std::ffi::c_int;
        (*ctxt).input = 0 as xmlParserInputPtr;
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).nameNr = 0 as std::ffi::c_int;
    (*ctxt).nameMax = 10 as std::ffi::c_int;
    (*ctxt).name = 0 as *const xmlChar;
    (*ctxt).nodeInfoTab = 0 as *mut xmlParserNodeInfo;
    (*ctxt).nodeInfoNr = 0 as std::ffi::c_int;
    (*ctxt).nodeInfoMax = 0 as std::ffi::c_int;
    if sax.is_null() {
        (*ctxt).sax = __htmlDefaultSAXHandler() as xmlSAXHandlerPtr as *mut _xmlSAXHandler;
    } else {
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        memcpy(
            sax as *mut std::ffi::c_void,
            __htmlDefaultSAXHandler() as *const std::ffi::c_void,
            ::core::mem::size_of::<xmlSAXHandlerV1>() as size_t,
        );
    }
    (*ctxt).userData = ctxt as *mut std::ffi::c_void;
    (*ctxt).myDoc = 0 as xmlDocPtr;
    (*ctxt).wellFormed = 1 as std::ffi::c_int;
    (*ctxt).replaceEntities = 0 as std::ffi::c_int;
    (*ctxt).linenumbers = *__xmlLineNumbersDefaultValue();
    (*ctxt).keepBlanks = *__xmlKeepBlanksDefaultValue();
    (*ctxt).html = 1 as std::ffi::c_int;
    (*ctxt).vctxt.finishDtd = XML_CTXT_FINISH_DTD_0;
    (*ctxt).vctxt.userData = ctxt as *mut std::ffi::c_void;
    (*ctxt).vctxt.error = Some(
        xmlParserValidityError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as xmlValidityErrorFunc;
    (*ctxt).vctxt.warning = Some(
        xmlParserValidityWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as xmlValidityWarningFunc;
    (*ctxt).record_info = 0 as std::ffi::c_int;
    (*ctxt).validate = 0 as std::ffi::c_int;
    (*ctxt).nbChars = 0 as std::ffi::c_long;
    (*ctxt).checkIndex = 0 as std::ffi::c_long;
    (*ctxt).catalogs = 0 as *mut std::ffi::c_void;
    xmlInitNodeInfoSeq(&mut (*ctxt).node_seq);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "4973:1"]
pub unsafe extern "C" fn htmlFreeParserCtxt(mut ctxt: htmlParserCtxtPtr) {
    xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
}
#[no_mangle]
#[c2rust::src_loc = "4987:1"]
pub unsafe extern "C" fn htmlNewParserCtxt() -> htmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    ctxt = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlParserCtxt>() as size_t
    ) as xmlParserCtxtPtr;
    if ctxt.is_null() {
        htmlErrMemory(
            0 as xmlParserCtxtPtr,
            b"NewParserCtxt: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as htmlParserCtxtPtr;
    }
    memset(
        ctxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlParserCtxt>() as size_t,
    );
    if htmlInitParserCtxt(ctxt as htmlParserCtxtPtr) < 0 as std::ffi::c_int {
        htmlFreeParserCtxt(ctxt as htmlParserCtxtPtr);
        return 0 as htmlParserCtxtPtr;
    }
    return ctxt as htmlParserCtxtPtr;
}
#[no_mangle]
#[c2rust::src_loc = "5014:1"]
pub unsafe extern "C" fn htmlCreateMemoryParserCtxt(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> htmlParserCtxtPtr {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if buffer.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    if size <= 0 as std::ffi::c_int {
        return 0 as htmlParserCtxtPtr;
    }
    ctxt = htmlNewParserCtxt() as xmlParserCtxtPtr;
    if ctxt.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    buf = xmlParserInputBufferCreateMem(buffer, size, XML_CHAR_ENCODING_NONE);
    if buf.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    input = xmlNewInputStream(ctxt);
    if input.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as htmlParserCtxtPtr;
    }
    (*input).filename = 0 as *const std::ffi::c_char;
    (*input).buf = buf;
    xmlBufResetInput((*buf).buffer, input);
    inputPush(ctxt, input);
    return ctxt as htmlParserCtxtPtr;
}
#[c2rust::src_loc = "5057:1"]
unsafe extern "C" fn htmlCreateDocParserCtxt(
    mut cur: *const xmlChar,
    mut encoding: *const std::ffi::c_char,
) -> htmlParserCtxtPtr {
    let mut len: std::ffi::c_int = 0;
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    if cur.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    len = xmlStrlen(cur);
    ctxt = htmlCreateMemoryParserCtxt(cur as *mut std::ffi::c_char, len);
    if ctxt.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    if !encoding.is_null() {
        let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
        let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        if !((*(*ctxt).input).encoding).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*(*ctxt).input).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*(*ctxt).input).encoding = xmlStrdup(encoding as *const xmlChar);
        enc = xmlParseCharEncoding(encoding);
        if enc as std::ffi::c_int != XML_CHAR_ENCODING_ERROR as std::ffi::c_int {
            xmlSwitchEncoding(ctxt as xmlParserCtxtPtr, enc);
            if (*ctxt).errNo == XML_ERR_UNSUPPORTED_ENCODING as std::ffi::c_int {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_UNSUPPORTED_ENCODING,
                    b"Unsupported encoding %s\n\0" as *const u8 as *const std::ffi::c_char,
                    encoding as *const xmlChar,
                    0 as *const xmlChar,
                );
            }
        } else {
            handler = xmlFindCharEncodingHandler(encoding);
            if !handler.is_null() {
                xmlSwitchToEncoding(ctxt as xmlParserCtxtPtr, handler);
            } else {
                htmlParseErr(
                    ctxt as xmlParserCtxtPtr,
                    XML_ERR_UNSUPPORTED_ENCODING,
                    b"Unsupported encoding %s\n\0" as *const u8 as *const std::ffi::c_char,
                    encoding as *const xmlChar,
                    0 as *const xmlChar,
                );
            }
        }
    }
    return ctxt;
}
#[c2rust::src_loc = "5130:1"]
unsafe extern "C" fn htmlParseLookupSequence(
    mut ctxt: htmlParserCtxtPtr,
    mut first: xmlChar,
    mut next: xmlChar,
    mut third: xmlChar,
    mut iscomment: std::ffi::c_int,
    mut ignoreattrval: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut base: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut in_0: htmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: *const xmlChar = 0 as *const xmlChar;
    let mut incomment: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut invalue: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut valdellim: std::ffi::c_char = 0 as std::ffi::c_char;
    in_0 = (*ctxt).input as htmlParserInputPtr;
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
    let mut current_block_35: u64;
    while base < len {
        if incomment == 0 && (base + 4 as std::ffi::c_int) < len && iscomment == 0 {
            if *buf.offset(base as isize) as std::ffi::c_int == '<' as i32
                && *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '!' as i32
                && *buf.offset((base + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '-' as i32
                && *buf.offset((base + 3 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '-' as i32
            {
                incomment = 1 as std::ffi::c_int;
                base += 2 as std::ffi::c_int;
            }
        }
        if ignoreattrval != 0 {
            if *buf.offset(base as isize) as std::ffi::c_int == '"' as i32
                || *buf.offset(base as isize) as std::ffi::c_int == '\'' as i32
            {
                if invalue != 0 {
                    if *buf.offset(base as isize) as std::ffi::c_int == valdellim as std::ffi::c_int
                    {
                        invalue = 0 as std::ffi::c_int;
                        current_block_35 = 4956146061682418353;
                    } else {
                        current_block_35 = 652864300344834934;
                    }
                } else {
                    valdellim = *buf.offset(base as isize) as std::ffi::c_char;
                    invalue = 1 as std::ffi::c_int;
                    current_block_35 = 4956146061682418353;
                }
            } else if invalue != 0 {
                current_block_35 = 4956146061682418353;
            } else {
                current_block_35 = 652864300344834934;
            }
        } else {
            current_block_35 = 652864300344834934;
        }
        match current_block_35 {
            652864300344834934 => {
                if incomment != 0 {
                    if base + 3 as std::ffi::c_int > len {
                        return -(1 as std::ffi::c_int);
                    }
                    if *buf.offset(base as isize) as std::ffi::c_int == '-' as i32
                        && *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                            == '-' as i32
                        && *buf.offset((base + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                            == '>' as i32
                    {
                        incomment = 0 as std::ffi::c_int;
                        base += 2 as std::ffi::c_int;
                    }
                } else if *buf.offset(base as isize) as std::ffi::c_int == first as std::ffi::c_int
                {
                    if third as std::ffi::c_int != 0 as std::ffi::c_int {
                        if *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                            != next as std::ffi::c_int
                            || *buf.offset((base + 2 as std::ffi::c_int) as isize)
                                as std::ffi::c_int
                                != third as std::ffi::c_int
                        {
                            current_block_35 = 4956146061682418353;
                        } else {
                            current_block_35 = 790185930182612747;
                        }
                    } else if next as std::ffi::c_int != 0 as std::ffi::c_int {
                        if *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                            != next as std::ffi::c_int
                        {
                            current_block_35 = 4956146061682418353;
                        } else {
                            current_block_35 = 790185930182612747;
                        }
                    } else {
                        current_block_35 = 790185930182612747;
                    }
                    match current_block_35 {
                        4956146061682418353 => {}
                        _ => {
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            return (base as std::ffi::c_long
                                - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                                as std::ffi::c_int;
                        }
                    }
                }
            }
            _ => {}
        }
        base += 1;
        base;
    }
    if incomment == 0 && invalue == 0 {
        (*ctxt).checkIndex = base as std::ffi::c_long;
    }
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "5259:1"]
unsafe extern "C" fn htmlParseLookupChars(
    mut ctxt: htmlParserCtxtPtr,
    mut stop: *const xmlChar,
    mut stopLen: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut base: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut in_0: htmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: *const xmlChar = 0 as *const xmlChar;
    let mut incomment: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    in_0 = (*ctxt).input as htmlParserInputPtr;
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
    while base < len {
        if incomment == 0 && (base + 4 as std::ffi::c_int) < len {
            if *buf.offset(base as isize) as std::ffi::c_int == '<' as i32
                && *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '!' as i32
                && *buf.offset((base + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '-' as i32
                && *buf.offset((base + 3 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '-' as i32
            {
                incomment = 1 as std::ffi::c_int;
                base += 2 as std::ffi::c_int;
            }
        }
        if incomment != 0 {
            if base + 3 as std::ffi::c_int > len {
                return -(1 as std::ffi::c_int);
            }
            if *buf.offset(base as isize) as std::ffi::c_int == '-' as i32
                && *buf.offset((base + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '-' as i32
                && *buf.offset((base + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    == '>' as i32
            {
                incomment = 0 as std::ffi::c_int;
                base += 2 as std::ffi::c_int;
            }
        } else {
            i = 0 as std::ffi::c_int;
            while i < stopLen {
                if *buf.offset(base as isize) as std::ffi::c_int
                    == *stop.offset(i as isize) as std::ffi::c_int
                {
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    return (base as std::ffi::c_long
                        - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                        as std::ffi::c_int;
                }
                i += 1;
                i;
            }
        }
        base += 1;
        base;
    }
    (*ctxt).checkIndex = base as std::ffi::c_long;
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "5327:1"]
unsafe extern "C" fn htmlParseTryOrFinish(
    mut ctxt: htmlParserCtxtPtr,
    mut terminate: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut in_0: htmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut avail: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlChar = 0;
    let mut next: xmlChar = 0;
    let mut node_info: htmlParserNodeInfo = _xmlParserNodeInfo {
        node: 0 as *const _xmlNode,
        begin_pos: 0,
        begin_line: 0,
        end_pos: 0,
        end_line: 0,
    };
    loop {
        in_0 = (*ctxt).input as htmlParserInputPtr;
        if in_0.is_null() {
            break;
        }
        if ((*in_0).buf).is_null() {
            avail = ((*in_0).length as std::ffi::c_long
                - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                as std::ffi::c_int;
        } else {
            avail = (xmlBufUse((*(*in_0).buf).buffer))
                .wrapping_sub(((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long as size_t)
                as std::ffi::c_int;
        }
        if avail == 0 as std::ffi::c_int && terminate != 0 {
            htmlAutoCloseOnEnd(ctxt);
            if (*ctxt).nameNr == 0 as std::ffi::c_int
                && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
            {
                (*ctxt).instate = XML_PARSER_EOF;
                if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                    ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                        (*ctxt).userData,
                    );
                }
            }
        }
        if avail < 1 as std::ffi::c_int {
            break;
        }
        cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
        if cur as std::ffi::c_int == 0 as std::ffi::c_int {
            (*ctxt).nbChars += 1 as std::ffi::c_long;
            (*(*ctxt).input).cur = ((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize);
            (*(*ctxt).input).col += 1 as std::ffi::c_int;
        } else {
            match (*ctxt).instate as std::ffi::c_int {
                -1 => {
                    break;
                }
                0 => {
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= cur as std::ffi::c_int
                            && cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || cur as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
                        if ((*in_0).buf).is_null() {
                            avail = ((*in_0).length as std::ffi::c_long
                                - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                                as std::ffi::c_int;
                        } else {
                            avail = (xmlBufUse((*(*in_0).buf).buffer))
                                .wrapping_sub(((*in_0).cur).offset_from((*in_0).base)
                                    as std::ffi::c_long
                                    as size_t)
                                as std::ffi::c_int;
                        }
                    }
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).setDocumentLocator).is_some() {
                        ((*(*ctxt).sax).setDocumentLocator).expect("non-null function pointer")(
                            (*ctxt).userData,
                            __xmlDefaultSAXLocator(),
                        );
                    }
                    if !((*ctxt).sax).is_null()
                        && ((*(*ctxt).sax).startDocument).is_some()
                        && (*ctxt).disableSAX == 0
                    {
                        ((*(*ctxt).sax).startDocument).expect("non-null function pointer")(
                            (*ctxt).userData,
                        );
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(2 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'D' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(3 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'O' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(4 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'C' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(5 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'T' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(6 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'Y' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(7 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'P' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(8 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'E' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseDocTypeDecl(ctxt);
                        (*ctxt).instate = XML_PARSER_PROLOG;
                    } else {
                        (*ctxt).instate = XML_PARSER_MISC;
                    }
                }
                1 => {
                    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
                    if ((*in_0).buf).is_null() {
                        avail = ((*in_0).length as std::ffi::c_long
                            - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                            as std::ffi::c_int;
                    } else {
                        avail =
                            (xmlBufUse((*(*in_0).buf).buffer))
                                .wrapping_sub(((*in_0).cur).offset_from((*in_0).base)
                                    as std::ffi::c_long
                                    as size_t) as std::ffi::c_int;
                    }
                    if avail < 1 as std::ffi::c_int {
                        break;
                    }
                    if avail < 2 as std::ffi::c_int {
                        if terminate == 0 {
                            break;
                        }
                        next = ' ' as i32 as xmlChar;
                    } else {
                        next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && *((*in_0).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                        && *((*in_0).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '-' as i32 as xmlChar,
                                '-' as i32 as xmlChar,
                                '>' as i32 as xmlChar,
                                1 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseComment(ctxt);
                        (*ctxt).instate = XML_PARSER_MISC;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '?' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParsePI(ctxt);
                        (*ctxt).instate = XML_PARSER_MISC;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(2 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'D' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(3 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'O' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(4 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'C' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(5 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'T' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(6 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'Y' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(7 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'P' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(8 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'E' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseDocTypeDecl(ctxt);
                        (*ctxt).instate = XML_PARSER_PROLOG;
                    } else {
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '!' as i32
                            && avail < 9 as std::ffi::c_int
                        {
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_START_TAG;
                    }
                }
                4 => {
                    htmlSkipBlankChars(ctxt as xmlParserCtxtPtr);
                    if ((*in_0).buf).is_null() {
                        avail = ((*in_0).length as std::ffi::c_long
                            - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                            as std::ffi::c_int;
                    } else {
                        avail =
                            (xmlBufUse((*(*in_0).buf).buffer))
                                .wrapping_sub(((*in_0).cur).offset_from((*in_0).base)
                                    as std::ffi::c_long
                                    as size_t) as std::ffi::c_int;
                    }
                    if avail < 2 as std::ffi::c_int {
                        break;
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && *((*in_0).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                        && *((*in_0).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '-' as i32 as xmlChar,
                                '-' as i32 as xmlChar,
                                '>' as i32 as xmlChar,
                                1 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseComment(ctxt);
                        (*ctxt).instate = XML_PARSER_PROLOG;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '?' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParsePI(ctxt);
                        (*ctxt).instate = XML_PARSER_PROLOG;
                    } else {
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '!' as i32
                            && avail < 4 as std::ffi::c_int
                        {
                            break;
                        }
                        (*ctxt).instate = XML_PARSER_START_TAG;
                    }
                }
                14 => {
                    if ((*in_0).buf).is_null() {
                        avail = ((*in_0).length as std::ffi::c_long
                            - ((*in_0).cur).offset_from((*in_0).base) as std::ffi::c_long)
                            as std::ffi::c_int;
                    } else {
                        avail =
                            (xmlBufUse((*(*in_0).buf).buffer))
                                .wrapping_sub(((*in_0).cur).offset_from((*in_0).base)
                                    as std::ffi::c_long
                                    as size_t) as std::ffi::c_int;
                    }
                    if avail < 1 as std::ffi::c_int {
                        break;
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= cur as std::ffi::c_int
                            && cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || cur as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        htmlParseCharData(ctxt);
                        break;
                    } else {
                        if avail < 2 as std::ffi::c_int {
                            break;
                        }
                        next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '!' as i32
                            && *((*in_0).cur).offset(2 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == '-' as i32
                            && *((*in_0).cur).offset(3 as std::ffi::c_int as isize)
                                as std::ffi::c_int
                                == '-' as i32
                        {
                            if terminate == 0
                                && htmlParseLookupSequence(
                                    ctxt,
                                    '-' as i32 as xmlChar,
                                    '-' as i32 as xmlChar,
                                    '>' as i32 as xmlChar,
                                    1 as std::ffi::c_int,
                                    1 as std::ffi::c_int,
                                ) < 0 as std::ffi::c_int
                            {
                                break;
                            }
                            htmlParseComment(ctxt);
                            (*ctxt).instate = XML_PARSER_EPILOG;
                        } else if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '?' as i32
                        {
                            if terminate == 0
                                && htmlParseLookupSequence(
                                    ctxt,
                                    '>' as i32 as xmlChar,
                                    0 as xmlChar,
                                    0 as xmlChar,
                                    0 as std::ffi::c_int,
                                    1 as std::ffi::c_int,
                                ) < 0 as std::ffi::c_int
                            {
                                break;
                            }
                            htmlParsePI(ctxt);
                            (*ctxt).instate = XML_PARSER_EPILOG;
                        } else {
                            if cur as std::ffi::c_int == '<' as i32
                                && next as std::ffi::c_int == '!' as i32
                                && avail < 4 as std::ffi::c_int
                            {
                                break;
                            }
                            (*ctxt).errNo = XML_ERR_DOCUMENT_END as std::ffi::c_int;
                            (*ctxt).wellFormed = 0 as std::ffi::c_int;
                            (*ctxt).instate = XML_PARSER_EOF;
                            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                                ((*(*ctxt).sax).endDocument).expect("non-null function pointer")(
                                    (*ctxt).userData,
                                );
                            }
                            break;
                        }
                    }
                }
                6 => {
                    let mut name: *const xmlChar = 0 as *const xmlChar;
                    let mut failed: std::ffi::c_int = 0;
                    let mut info: *const htmlElemDesc = 0 as *const htmlElemDesc;
                    if avail < 1 as std::ffi::c_int {
                        break;
                    }
                    if avail < 2 as std::ffi::c_int {
                        if terminate == 0 {
                            break;
                        }
                        next = ' ' as i32 as xmlChar;
                    } else {
                        next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    if cur as std::ffi::c_int != '<' as i32 {
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    } else if next as std::ffi::c_int == '/' as i32 {
                        (*ctxt).instate = XML_PARSER_END_TAG;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    } else {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        if (*ctxt).record_info != 0 {
                            node_info.begin_pos = ((*(*ctxt).input).consumed).wrapping_add(
                                ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                                    as std::ffi::c_long
                                    as std::ffi::c_ulong,
                            );
                            node_info.begin_line = (*(*ctxt).input).line as std::ffi::c_ulong;
                        }
                        failed = htmlParseStartTag(ctxt);
                        name = (*ctxt).name;
                        if failed == -(1 as std::ffi::c_int) || name.is_null() {
                            if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
                                xmlNextChar(ctxt as xmlParserCtxtPtr);
                            }
                        } else {
                            info = htmlTagLookup(name);
                            if info.is_null() {
                                htmlParseErr(
                                    ctxt as xmlParserCtxtPtr,
                                    XML_HTML_UNKNOWN_TAG,
                                    b"Tag %s invalid\n\0" as *const u8 as *const std::ffi::c_char,
                                    name,
                                    0 as *const xmlChar,
                                );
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
                                if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endElement).is_some()
                                {
                                    ((*(*ctxt).sax).endElement).expect("non-null function pointer")(
                                        (*ctxt).userData,
                                        name,
                                    );
                                }
                                htmlnamePop(ctxt);
                                (*ctxt).instate = XML_PARSER_CONTENT;
                            } else if *(*(*ctxt).input).cur as std::ffi::c_int == '>' as i32 {
                                xmlNextChar(ctxt as xmlParserCtxtPtr);
                                if !info.is_null() && (*info).empty as std::ffi::c_int != 0 {
                                    if !((*ctxt).sax).is_null()
                                        && ((*(*ctxt).sax).endElement).is_some()
                                    {
                                        ((*(*ctxt).sax).endElement)
                                            .expect("non-null function pointer")(
                                            (*ctxt).userData,
                                            name,
                                        );
                                    }
                                    htmlnamePop(ctxt);
                                }
                                if (*ctxt).record_info != 0 {
                                    htmlNodeInfoPush(ctxt, &mut node_info);
                                }
                                (*ctxt).instate = XML_PARSER_CONTENT;
                            } else {
                                htmlParseErr(
                                    ctxt as xmlParserCtxtPtr,
                                    XML_ERR_GT_REQUIRED,
                                    b"Couldn't find end of Start Tag %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    name,
                                    0 as *const xmlChar,
                                );
                                if xmlStrEqual(name, (*ctxt).name) != 0 {
                                    nodePop(ctxt as xmlParserCtxtPtr);
                                    htmlnamePop(ctxt);
                                }
                                if (*ctxt).record_info != 0 {
                                    htmlNodeInfoPush(ctxt, &mut node_info);
                                }
                                (*ctxt).instate = XML_PARSER_CONTENT;
                            }
                        }
                    }
                }
                7 => {
                    let mut cons: std::ffi::c_long = 0;
                    if (*ctxt).token != 0 as std::ffi::c_int {
                        let mut chr: [xmlChar; 2] = [
                            0 as std::ffi::c_int as xmlChar,
                            0 as std::ffi::c_int as xmlChar,
                        ];
                        chr[0 as std::ffi::c_int as usize] = (*ctxt).token as xmlChar;
                        htmlCheckParagraph(ctxt);
                        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).characters).is_some() {
                            ((*(*ctxt).sax).characters).expect("non-null function pointer")(
                                (*ctxt).userData,
                                chr.as_mut_ptr(),
                                1 as std::ffi::c_int,
                            );
                        }
                        (*ctxt).token = 0 as std::ffi::c_int;
                        (*ctxt).checkIndex = 0 as std::ffi::c_long;
                    }
                    if avail == 1 as std::ffi::c_int && terminate != 0 {
                        cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                        if cur as std::ffi::c_int != '<' as i32
                            && cur as std::ffi::c_int != '&' as i32
                        {
                            if !((*ctxt).sax).is_null() {
                                if cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= cur as std::ffi::c_int
                                        && cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    if (*ctxt).keepBlanks != 0 {
                                        if ((*(*ctxt).sax).characters).is_some() {
                                            ((*(*ctxt).sax).characters)
                                                .expect("non-null function pointer")(
                                                (*ctxt).userData,
                                                &*((*in_0).cur)
                                                    .offset(0 as std::ffi::c_int as isize),
                                                1 as std::ffi::c_int,
                                            );
                                        }
                                    } else if ((*(*ctxt).sax).ignorableWhitespace).is_some() {
                                        ((*(*ctxt).sax).ignorableWhitespace)
                                            .expect("non-null function pointer")(
                                            (*ctxt).userData,
                                            &*((*in_0).cur).offset(0 as std::ffi::c_int as isize),
                                            1 as std::ffi::c_int,
                                        );
                                    }
                                } else {
                                    htmlCheckParagraph(ctxt);
                                    if ((*(*ctxt).sax).characters).is_some() {
                                        ((*(*ctxt).sax).characters)
                                            .expect("non-null function pointer")(
                                            (*ctxt).userData,
                                            &*((*in_0).cur).offset(0 as std::ffi::c_int as isize),
                                            1 as std::ffi::c_int,
                                        );
                                    }
                                }
                            }
                            (*ctxt).token = 0 as std::ffi::c_int;
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            (*in_0).cur = ((*in_0).cur).offset(1);
                            (*in_0).cur;
                            continue;
                        }
                    }
                    if avail < 2 as std::ffi::c_int {
                        break;
                    }
                    cur = *((*in_0).cur).offset(0 as std::ffi::c_int as isize);
                    next = *((*in_0).cur).offset(1 as std::ffi::c_int as isize);
                    cons = (*ctxt).nbChars;
                    if xmlStrEqual(
                        (*ctxt).name,
                        b"script\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                        || xmlStrEqual(
                            (*ctxt).name,
                            b"style\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                    {
                        if terminate == 0 {
                            let mut idx: std::ffi::c_int = 0;
                            let mut val: xmlChar = 0;
                            idx = htmlParseLookupSequence(
                                ctxt,
                                '<' as i32 as xmlChar,
                                '/' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                0 as std::ffi::c_int,
                            );
                            if idx < 0 as std::ffi::c_int {
                                break;
                            }
                            val = *((*in_0).cur).offset((idx + 2 as std::ffi::c_int) as isize);
                            if val as std::ffi::c_int == 0 as std::ffi::c_int {
                                break;
                            }
                        }
                        htmlParseScript(ctxt);
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '/' as i32
                        {
                            (*ctxt).instate = XML_PARSER_END_TAG;
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            continue;
                        }
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(2 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(2 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'D' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(3 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(3 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'O' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(4 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(4 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'C' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(5 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(5 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'T' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(6 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(6 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'Y' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(7 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(7 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'P' as i32
                        && ({
                            let mut __res: std::ffi::c_int = 0;
                            if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong
                                > 1 as std::ffi::c_ulong
                            {
                                if 0 != 0 {
                                    let mut __c: std::ffi::c_int = *((*(*ctxt).input).cur)
                                        .offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int;
                                    __res = (if __c < -(128 as std::ffi::c_int)
                                        || __c > 255 as std::ffi::c_int
                                    {
                                        __c as __int32_t
                                    } else {
                                        *(*__ctype_toupper_loc()).offset(__c as isize)
                                    })
                                        as std::ffi::c_int;
                                } else {
                                    __res = toupper(
                                        *((*(*ctxt).input).cur)
                                            .offset(8 as std::ffi::c_int as isize)
                                            as std::ffi::c_int,
                                    );
                                }
                            } else {
                                __res = *(*__ctype_toupper_loc()).offset(
                                    *((*(*ctxt).input).cur).offset(8 as std::ffi::c_int as isize)
                                        as std::ffi::c_int
                                        as isize,
                                ) as std::ffi::c_int;
                            }
                            __res
                        }) == 'E' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseErr(
                            ctxt as xmlParserCtxtPtr,
                            XML_HTML_STRUCURE_ERROR,
                            b"Misplaced DOCTYPE declaration\n\0" as *const u8
                                as *const std::ffi::c_char,
                            b"DOCTYPE\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            0 as *const xmlChar,
                        );
                        htmlParseDocTypeDecl(ctxt);
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '!' as i32
                        && *((*in_0).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                        && *((*in_0).cur).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '-' as i32 as xmlChar,
                                '-' as i32 as xmlChar,
                                '>' as i32 as xmlChar,
                                1 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParseComment(ctxt);
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    } else if cur as std::ffi::c_int == '<' as i32
                        && next as std::ffi::c_int == '?' as i32
                    {
                        if terminate == 0
                            && htmlParseLookupSequence(
                                ctxt,
                                '>' as i32 as xmlChar,
                                0 as xmlChar,
                                0 as xmlChar,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            ) < 0 as std::ffi::c_int
                        {
                            break;
                        }
                        htmlParsePI(ctxt);
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    } else {
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '!' as i32
                            && avail < 4 as std::ffi::c_int
                        {
                            break;
                        }
                        if cur as std::ffi::c_int == '<' as i32
                            && next as std::ffi::c_int == '/' as i32
                        {
                            (*ctxt).instate = XML_PARSER_END_TAG;
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            continue;
                        } else if cur as std::ffi::c_int == '<' as i32 {
                            (*ctxt).instate = XML_PARSER_START_TAG;
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            continue;
                        } else if cur as std::ffi::c_int == '&' as i32 {
                            if terminate == 0
                                && htmlParseLookupChars(
                                    ctxt,
                                    b"; >/\0" as *const u8 as *const std::ffi::c_char
                                        as *mut xmlChar,
                                    4 as std::ffi::c_int,
                                ) < 0 as std::ffi::c_int
                            {
                                break;
                            }
                            htmlParseReference(ctxt);
                        } else {
                            if terminate == 0
                                && htmlParseLookupChars(
                                    ctxt,
                                    b"<&\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                    2 as std::ffi::c_int,
                                ) < 0 as std::ffi::c_int
                            {
                                break;
                            }
                            (*ctxt).checkIndex = 0 as std::ffi::c_long;
                            htmlParseCharData(ctxt);
                        }
                    }
                    if !(cons == (*ctxt).nbChars) {
                        continue;
                    }
                    if !((*ctxt).node).is_null() {
                        htmlParseErr(
                            ctxt as xmlParserCtxtPtr,
                            XML_ERR_INTERNAL_ERROR,
                            b"detected an error in element content\n\0" as *const u8
                                as *const std::ffi::c_char,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                        );
                    }
                    xmlNextChar(ctxt as xmlParserCtxtPtr);
                }
                9 => {
                    if avail < 2 as std::ffi::c_int {
                        break;
                    }
                    if terminate == 0
                        && htmlParseLookupSequence(
                            ctxt,
                            '>' as i32 as xmlChar,
                            0 as xmlChar,
                            0 as xmlChar,
                            0 as std::ffi::c_int,
                            1 as std::ffi::c_int,
                        ) < 0 as std::ffi::c_int
                    {
                        break;
                    }
                    htmlParseEndTag(ctxt);
                    if (*ctxt).nameNr == 0 as std::ffi::c_int {
                        (*ctxt).instate = XML_PARSER_EPILOG;
                    } else {
                        (*ctxt).instate = XML_PARSER_CONTENT;
                    }
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                8 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == CDATA\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                3 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == DTD\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                5 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == COMMENT\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                2 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == PI\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                10 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == ENTITY_DECL\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                11 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == ENTITY_VALUE\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                12 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == ATTRIBUTE_VALUE\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_START_TAG;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                13 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == XML_PARSER_SYSTEM_LITERAL\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                15 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == XML_PARSER_IGNORE\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                16 => {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INTERNAL_ERROR,
                        b"HPP: internal error, state == XML_PARSER_LITERAL\n\0" as *const u8
                            as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    (*ctxt).instate = XML_PARSER_CONTENT;
                    (*ctxt).checkIndex = 0 as std::ffi::c_long;
                }
                _ => {}
            }
        }
    }
    if avail == 0 as std::ffi::c_int && terminate != 0 {
        htmlAutoCloseOnEnd(ctxt);
        if (*ctxt).nameNr == 0 as std::ffi::c_int
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
        {
            (*ctxt).instate = XML_PARSER_EOF;
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
            }
        }
    }
    if (*ctxt).options & HTML_PARSE_NODEFDTD as std::ffi::c_int == 0
        && !((*ctxt).myDoc).is_null()
        && (terminate != 0
            || (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
            || (*ctxt).instate as std::ffi::c_int == XML_PARSER_EPILOG as std::ffi::c_int)
    {
        let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
        dtd = xmlGetIntSubset((*ctxt).myDoc as *const xmlDoc);
        if dtd.is_null() {
            (*(*ctxt).myDoc).intSubset = xmlCreateIntSubset(
                (*ctxt).myDoc,
                b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                b"-//W3C//DTD HTML 4.0 Transitional//EN\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
                b"http://www.w3.org/TR/REC-html40/loose.dtd\0" as *const u8
                    as *const std::ffi::c_char as *mut xmlChar,
            ) as *mut _xmlDtd;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6107:1"]
pub unsafe extern "C" fn htmlParseChunk(
    mut ctxt: htmlParserCtxtPtr,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut terminate: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() || ((*ctxt).input).is_null() {
        htmlParseErr(
            ctxt as xmlParserCtxtPtr,
            XML_ERR_INTERNAL_ERROR,
            b"htmlParseChunk: context error\n\0" as *const u8 as *const std::ffi::c_char,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return XML_ERR_INTERNAL_ERROR as std::ffi::c_int;
    }
    if size > 0 as std::ffi::c_int
        && !chunk.is_null()
        && !((*ctxt).input).is_null()
        && !((*(*ctxt).input).buf).is_null()
        && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
    {
        let mut base: size_t = xmlBufGetInputBase((*(*(*ctxt).input).buf).buffer, (*ctxt).input);
        let mut cur: size_t =
            ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base) as std::ffi::c_long as size_t;
        let mut res: std::ffi::c_int = 0;
        res = xmlParserInputBufferPush((*(*ctxt).input).buf, size, chunk);
        if res < 0 as std::ffi::c_int {
            (*ctxt).errNo = XML_PARSER_EOF as std::ffi::c_int;
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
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
                let mut current: size_t = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
                    as std::ffi::c_long as size_t;
                nbchars = xmlCharEncInput(in_0, terminate);
                if nbchars < 0 as std::ffi::c_int {
                    htmlParseErr(
                        ctxt as xmlParserCtxtPtr,
                        XML_ERR_INVALID_ENCODING,
                        b"encoder error\n\0" as *const u8 as *const std::ffi::c_char,
                        0 as *const xmlChar,
                        0 as *const xmlChar,
                    );
                    return XML_ERR_INVALID_ENCODING as std::ffi::c_int;
                }
                xmlBufSetInputBaseCur((*in_0).buffer, (*ctxt).input, base_0, current);
            }
        }
    }
    htmlParseTryOrFinish(ctxt, terminate);
    if terminate != 0 {
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_EPILOG as std::ffi::c_int
            && (*ctxt).instate as std::ffi::c_int != XML_PARSER_MISC as std::ffi::c_int
        {
            (*ctxt).errNo = XML_ERR_DOCUMENT_END as std::ffi::c_int;
            (*ctxt).wellFormed = 0 as std::ffi::c_int;
        }
        if (*ctxt).instate as std::ffi::c_int != XML_PARSER_EOF as std::ffi::c_int {
            if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).endDocument).is_some() {
                ((*(*ctxt).sax).endDocument).expect("non-null function pointer")((*ctxt).userData);
            }
        }
        (*ctxt).instate = XML_PARSER_EOF;
    }
    return (*ctxt).errNo as xmlParserErrors as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6193:1"]
pub unsafe extern "C" fn htmlCreatePushParserCtxt(
    mut sax: htmlSAXHandlerPtr,
    mut user_data: *mut std::ffi::c_void,
    mut chunk: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut filename: *const std::ffi::c_char,
    mut enc: xmlCharEncoding,
) -> htmlParserCtxtPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: htmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    xmlInitParser();
    buf = xmlAllocParserInputBuffer(enc);
    if buf.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    ctxt = htmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(buf);
        return 0 as htmlParserCtxtPtr;
    }
    if enc as std::ffi::c_int == XML_CHAR_ENCODING_UTF8 as std::ffi::c_int
        || !((*buf).encoder).is_null()
    {
        (*ctxt).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
    }
    if !sax.is_null() {
        if (*ctxt).sax != __htmlDefaultSAXHandler() as xmlSAXHandlerPtr {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            htmlSAXHandler,
        >() as size_t) as htmlSAXHandlerPtr as *mut _xmlSAXHandler;
        if ((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
            xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
            return 0 as htmlParserCtxtPtr;
        }
        memcpy(
            (*ctxt).sax as *mut std::ffi::c_void,
            sax as *const std::ffi::c_void,
            ::core::mem::size_of::<htmlSAXHandler>() as size_t,
        );
        if !user_data.is_null() {
            (*ctxt).userData = user_data;
        }
    }
    if filename.is_null() {
        (*ctxt).directory = 0 as *mut std::ffi::c_char;
    } else {
        (*ctxt).directory = xmlParserGetDirectory(filename);
    }
    inputStream = htmlNewInputStream(ctxt);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
        xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
        return 0 as htmlParserCtxtPtr;
    }
    if filename.is_null() {
        (*inputStream).filename = 0 as *const std::ffi::c_char;
    } else {
        (*inputStream).filename =
            xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
    }
    (*inputStream).buf = buf;
    xmlBufResetInput((*buf).buffer, inputStream as xmlParserInputPtr);
    inputPush(ctxt as xmlParserCtxtPtr, inputStream as xmlParserInputPtr);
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
    (*ctxt).progressive = 1 as std::ffi::c_int;
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "6282:1"]
pub unsafe extern "C" fn htmlSAXParseDoc(
    mut cur: *const xmlChar,
    mut encoding: *const std::ffi::c_char,
    mut sax: htmlSAXHandlerPtr,
    mut userData: *mut std::ffi::c_void,
) -> htmlDocPtr {
    let mut ret: htmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    if cur.is_null() {
        return 0 as htmlDocPtr;
    }
    ctxt = htmlCreateDocParserCtxt(cur, encoding);
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    if !sax.is_null() {
        if !((*ctxt).sax).is_null() {
            xmlFree.expect("non-null function pointer")((*ctxt).sax as *mut std::ffi::c_void);
        }
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = userData;
    }
    htmlParseDocument(ctxt);
    ret = (*ctxt).myDoc as htmlDocPtr;
    if !sax.is_null() {
        (*ctxt).sax = 0 as *mut _xmlSAXHandler;
        (*ctxt).userData = 0 as *mut std::ffi::c_void;
    }
    htmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6322:1"]
pub unsafe extern "C" fn htmlParseDoc(
    mut cur: *const xmlChar,
    mut encoding: *const std::ffi::c_char,
) -> htmlDocPtr {
    return htmlSAXParseDoc(
        cur,
        encoding,
        0 as htmlSAXHandlerPtr,
        0 as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "6339:1"]
pub unsafe extern "C" fn htmlCreateFileParserCtxt(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
) -> htmlParserCtxtPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: htmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut canonicFilename: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut content: *mut xmlChar = 0 as *mut xmlChar;
    let mut content_line: *mut xmlChar =
        b"charset=\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    if filename.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    ctxt = htmlNewParserCtxt();
    if ctxt.is_null() {
        return 0 as htmlParserCtxtPtr;
    }
    canonicFilename = xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
    if canonicFilename.is_null() {
        if ((*__xmlDefaultSAXHandler()).error).is_some() {
            ((*__xmlDefaultSAXHandler()).error).expect("non-null function pointer")(
                0 as *mut std::ffi::c_void,
                b"out of memory\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
        return 0 as htmlParserCtxtPtr;
    }
    inputStream = xmlLoadExternalEntity(
        canonicFilename,
        0 as *const std::ffi::c_char,
        ctxt as xmlParserCtxtPtr,
    ) as htmlParserInputPtr;
    xmlFree.expect("non-null function pointer")(canonicFilename as *mut std::ffi::c_void);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
        return 0 as htmlParserCtxtPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, inputStream as xmlParserInputPtr);
    if !encoding.is_null() {
        let mut l: size_t = strlen(encoding);
        if l < 1000 as size_t {
            content = xmlMallocAtomic.expect("non-null function pointer")(
                (xmlStrlen(content_line) as size_t)
                    .wrapping_add(l)
                    .wrapping_add(1 as size_t),
            ) as *mut xmlChar;
            if !content.is_null() {
                strcpy(
                    content as *mut std::ffi::c_char,
                    content_line as *mut std::ffi::c_char,
                );
                strcat(
                    content as *mut std::ffi::c_char,
                    encoding as *mut std::ffi::c_char,
                );
                htmlCheckEncoding(ctxt, content);
                xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
            }
        }
    }
    return ctxt;
}
#[no_mangle]
#[c2rust::src_loc = "6409:1"]
pub unsafe extern "C" fn htmlSAXParseFile(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut sax: htmlSAXHandlerPtr,
    mut userData: *mut std::ffi::c_void,
) -> htmlDocPtr {
    let mut ret: htmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut oldsax: htmlSAXHandlerPtr = 0 as htmlSAXHandlerPtr;
    xmlInitParser();
    ctxt = htmlCreateFileParserCtxt(filename, encoding);
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    if !sax.is_null() {
        oldsax = (*ctxt).sax as htmlSAXHandlerPtr;
        (*ctxt).sax = sax as *mut _xmlSAXHandler;
        (*ctxt).userData = userData;
    }
    htmlParseDocument(ctxt);
    ret = (*ctxt).myDoc as htmlDocPtr;
    if !sax.is_null() {
        (*ctxt).sax = oldsax as *mut _xmlSAXHandler;
        (*ctxt).userData = 0 as *mut std::ffi::c_void;
    }
    htmlFreeParserCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6449:1"]
pub unsafe extern "C" fn htmlParseFile(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
) -> htmlDocPtr {
    return htmlSAXParseFile(
        filename,
        encoding,
        0 as htmlSAXHandlerPtr,
        0 as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "6463:1"]
pub unsafe extern "C" fn htmlHandleOmittedElem(mut val: std::ffi::c_int) -> std::ffi::c_int {
    let mut old: std::ffi::c_int = htmlOmittedDefaultValue;
    htmlOmittedDefaultValue = val;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "6481:1"]
pub unsafe extern "C" fn htmlElementAllowedHere(
    mut parent: *const htmlElemDesc,
    mut elt: *const xmlChar,
) -> std::ffi::c_int {
    let mut p: *mut *const std::ffi::c_char = 0 as *mut *const std::ffi::c_char;
    if elt.is_null() || parent.is_null() || ((*parent).subelts).is_null() {
        return 0 as std::ffi::c_int;
    }
    p = (*parent).subelts;
    while !(*p).is_null() {
        if xmlStrcmp(*p as *const xmlChar, elt) == 0 {
            return 1 as std::ffi::c_int;
        }
        p = p.offset(1);
        p;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6504:1"]
pub unsafe extern "C" fn htmlElementStatusHere(
    mut parent: *const htmlElemDesc,
    mut elt: *const htmlElemDesc,
) -> htmlStatus {
    if parent.is_null() || elt.is_null() {
        return HTML_INVALID;
    }
    if htmlElementAllowedHere(parent, (*elt).name as *const xmlChar) == 0 {
        return HTML_INVALID;
    }
    return (if (*elt).dtd as std::ffi::c_int == 0 as std::ffi::c_int {
        HTML_VALID as std::ffi::c_int
    } else {
        HTML_DEPRECATED as std::ffi::c_int
    }) as htmlStatus;
}
#[no_mangle]
#[c2rust::src_loc = "6524:1"]
pub unsafe extern "C" fn htmlAttrAllowed(
    mut elt: *const htmlElemDesc,
    mut attr: *const xmlChar,
    mut legacy: std::ffi::c_int,
) -> htmlStatus {
    let mut p: *mut *const std::ffi::c_char = 0 as *mut *const std::ffi::c_char;
    if elt.is_null() || attr.is_null() {
        return HTML_INVALID;
    }
    if !((*elt).attrs_req).is_null() {
        p = (*elt).attrs_req;
        while !(*p).is_null() {
            if xmlStrcmp(*p as *const xmlChar, attr) == 0 {
                return HTML_REQUIRED;
            }
            p = p.offset(1);
            p;
        }
    }
    if !((*elt).attrs_opt).is_null() {
        p = (*elt).attrs_opt;
        while !(*p).is_null() {
            if xmlStrcmp(*p as *const xmlChar, attr) == 0 {
                return HTML_VALID;
            }
            p = p.offset(1);
            p;
        }
    }
    if legacy != 0 && !((*elt).attrs_depr).is_null() {
        p = (*elt).attrs_depr;
        while !(*p).is_null() {
            if xmlStrcmp(*p as *const xmlChar, attr) == 0 {
                return HTML_DEPRECATED;
            }
            p = p.offset(1);
            p;
        }
    }
    return HTML_INVALID;
}
#[no_mangle]
#[c2rust::src_loc = "6562:1"]
pub unsafe extern "C" fn htmlNodeStatus(
    node: htmlNodePtr,
    mut legacy: std::ffi::c_int,
) -> htmlStatus {
    if node.is_null() {
        return HTML_INVALID;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            return (if legacy != 0 {
                (if htmlElementAllowedHere(htmlTagLookup((*(*node).parent).name), (*node).name) != 0
                {
                    HTML_VALID as std::ffi::c_int
                } else {
                    HTML_INVALID as std::ffi::c_int
                }) as std::ffi::c_uint
            } else {
                htmlElementStatusHere(
                    htmlTagLookup((*(*node).parent).name),
                    htmlTagLookup((*node).name),
                ) as std::ffi::c_uint
            }) as htmlStatus;
        }
        2 => {
            return htmlAttrAllowed(htmlTagLookup((*(*node).parent).name), (*node).name, legacy);
        }
        _ => return HTML_NA,
    };
}
#[no_mangle]
#[c2rust::src_loc = "6606:1"]
pub unsafe extern "C" fn htmlCtxtReset(mut ctxt: htmlParserCtxtPtr) {
    let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if ctxt.is_null() {
        return;
    }
    xmlInitParser();
    dict = (*ctxt).dict;
    loop {
        input = inputPop(ctxt as xmlParserCtxtPtr);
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
    (*ctxt).html = 1 as std::ffi::c_int;
    (*ctxt).external = 0 as std::ffi::c_int;
    (*ctxt).instate = XML_PARSER_START;
    (*ctxt).token = 0 as std::ffi::c_int;
    (*ctxt).wellFormed = 1 as std::ffi::c_int;
    (*ctxt).nsWellFormed = 1 as std::ffi::c_int;
    (*ctxt).disableSAX = 0 as std::ffi::c_int;
    (*ctxt).valid = 1 as std::ffi::c_int;
    (*ctxt).vctxt.userData = ctxt as *mut std::ffi::c_void;
    (*ctxt).vctxt.error = Some(
        xmlParserValidityError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as xmlValidityErrorFunc;
    (*ctxt).vctxt.warning = Some(
        xmlParserValidityWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as xmlValidityWarningFunc;
    (*ctxt).record_info = 0 as std::ffi::c_int;
    (*ctxt).nbChars = 0 as std::ffi::c_long;
    (*ctxt).checkIndex = 0 as std::ffi::c_long;
    (*ctxt).inSubset = 0 as std::ffi::c_int;
    (*ctxt).errNo = XML_ERR_OK as std::ffi::c_int;
    (*ctxt).depth = 0 as std::ffi::c_int;
    (*ctxt).charset = XML_CHAR_ENCODING_NONE as std::ffi::c_int;
    (*ctxt).catalogs = 0 as *mut std::ffi::c_void;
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
}
#[no_mangle]
#[c2rust::src_loc = "6698:1"]
pub unsafe extern "C" fn htmlCtxtUseOptions(
    mut ctxt: htmlParserCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if options & HTML_PARSE_NOWARNING as std::ffi::c_int != 0 {
        (*(*ctxt).sax).warning = None;
        (*ctxt).vctxt.warning = None;
        options -= XML_PARSE_NOWARNING as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NOWARNING as std::ffi::c_int;
    }
    if options & HTML_PARSE_NOERROR as std::ffi::c_int != 0 {
        (*(*ctxt).sax).error = None;
        (*ctxt).vctxt.error = None;
        (*(*ctxt).sax).fatalError = None;
        options -= XML_PARSE_NOERROR as std::ffi::c_int;
        (*ctxt).options |= XML_PARSE_NOERROR as std::ffi::c_int;
    }
    if options & HTML_PARSE_PEDANTIC as std::ffi::c_int != 0 {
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
    if options & HTML_PARSE_RECOVER as std::ffi::c_int != 0 {
        (*ctxt).recovery = 1 as std::ffi::c_int;
        options -= HTML_PARSE_RECOVER as std::ffi::c_int;
    } else {
        (*ctxt).recovery = 0 as std::ffi::c_int;
    }
    if options & HTML_PARSE_COMPACT as std::ffi::c_int != 0 {
        (*ctxt).options |= HTML_PARSE_COMPACT as std::ffi::c_int;
        options -= HTML_PARSE_COMPACT as std::ffi::c_int;
    }
    if options & XML_PARSE_HUGE as std::ffi::c_int != 0 {
        (*ctxt).options |= XML_PARSE_HUGE as std::ffi::c_int;
        options -= XML_PARSE_HUGE as std::ffi::c_int;
    }
    if options & HTML_PARSE_NODEFDTD as std::ffi::c_int != 0 {
        (*ctxt).options |= HTML_PARSE_NODEFDTD as std::ffi::c_int;
        options -= HTML_PARSE_NODEFDTD as std::ffi::c_int;
    }
    if options & HTML_PARSE_IGNORE_ENC as std::ffi::c_int != 0 {
        (*ctxt).options |= HTML_PARSE_IGNORE_ENC as std::ffi::c_int;
        options -= HTML_PARSE_IGNORE_ENC as std::ffi::c_int;
    }
    if options & HTML_PARSE_NOIMPLIED as std::ffi::c_int != 0 {
        (*ctxt).options |= HTML_PARSE_NOIMPLIED as std::ffi::c_int;
        options -= HTML_PARSE_NOIMPLIED as std::ffi::c_int;
    }
    (*ctxt).dictNames = 0 as std::ffi::c_int;
    return options;
}
#[c2rust::src_loc = "6771:1"]
unsafe extern "C" fn htmlDoRead(
    mut ctxt: htmlParserCtxtPtr,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
    mut reuse: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ret: htmlDocPtr = 0 as *mut xmlDoc;
    htmlCtxtUseOptions(ctxt, options);
    (*ctxt).html = 1 as std::ffi::c_int;
    if !encoding.is_null() {
        let mut hdlr: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        hdlr = xmlFindCharEncodingHandler(encoding);
        if !hdlr.is_null() {
            xmlSwitchToEncoding(ctxt as xmlParserCtxtPtr, hdlr);
            if !((*(*ctxt).input).encoding).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*(*ctxt).input).encoding as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*(*ctxt).input).encoding = xmlStrdup(encoding as *mut xmlChar);
        }
    }
    if !URL.is_null() && !((*ctxt).input).is_null() && ((*(*ctxt).input).filename).is_null() {
        (*(*ctxt).input).filename = xmlStrdup(URL as *const xmlChar) as *mut std::ffi::c_char;
    }
    htmlParseDocument(ctxt);
    ret = (*ctxt).myDoc as htmlDocPtr;
    (*ctxt).myDoc = 0 as xmlDocPtr;
    if reuse == 0 {
        if (*ctxt).dictNames != 0 && !ret.is_null() && (*ret).dict == (*ctxt).dict {
            (*ctxt).dict = 0 as xmlDictPtr;
        }
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6817:1"]
pub unsafe extern "C" fn htmlReadDoc(
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    if cur.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    ctxt = htmlCreateDocParserCtxt(cur, 0 as *const std::ffi::c_char);
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    return htmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6842:1"]
pub unsafe extern "C" fn htmlReadFile(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = htmlCreateFileParserCtxt(filename, encoding);
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    return htmlDoRead(
        ctxt,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        options,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "6866:1"]
pub unsafe extern "C" fn htmlReadMemory(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    xmlInitParser();
    ctxt = xmlCreateMemoryParserCtxt(buffer, size) as htmlParserCtxtPtr;
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    htmlDefaultSAXHandlerInit();
    if !((*ctxt).sax).is_null() {
        memcpy(
            (*ctxt).sax as *mut std::ffi::c_void,
            __htmlDefaultSAXHandler() as *const std::ffi::c_void,
            ::core::mem::size_of::<xmlSAXHandlerV1>() as size_t,
        );
    }
    return htmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6892:1"]
pub unsafe extern "C" fn htmlReadFd(
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if fd < 0 as std::ffi::c_int {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    xmlInitParser();
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as htmlDocPtr;
    }
    ctxt = xmlNewParserCtxt() as htmlParserCtxtPtr;
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as htmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt as xmlParserCtxtPtr, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6935:1"]
pub unsafe extern "C" fn htmlReadIO(
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut ctxt: htmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ioread.is_none() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as htmlDocPtr;
    }
    ctxt = htmlNewParserCtxt();
    if ctxt.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as htmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt as xmlParserCtxtPtr, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        xmlFreeParserCtxt(ctxt as xmlParserCtxtPtr);
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6982:1"]
pub unsafe extern "C" fn htmlCtxtReadDoc(
    mut ctxt: htmlParserCtxtPtr,
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if cur.is_null() {
        return 0 as htmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    htmlCtxtReset(ctxt);
    stream = xmlNewStringInputStream(ctxt as xmlParserCtxtPtr, cur);
    if stream.is_null() {
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "7016:1"]
pub unsafe extern "C" fn htmlCtxtReadFile(
    mut ctxt: htmlParserCtxtPtr,
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if filename.is_null() {
        return 0 as htmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    htmlCtxtReset(ctxt);
    stream = xmlLoadExternalEntity(
        filename,
        0 as *const std::ffi::c_char,
        ctxt as xmlParserCtxtPtr,
    );
    if stream.is_null() {
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(
        ctxt,
        0 as *const std::ffi::c_char,
        encoding,
        options,
        1 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "7052:1"]
pub unsafe extern "C" fn htmlCtxtReadMemory(
    mut ctxt: htmlParserCtxtPtr,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    if buffer.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    htmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateMem(buffer, size, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as htmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt as xmlParserCtxtPtr, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "7095:1"]
pub unsafe extern "C" fn htmlCtxtReadFd(
    mut ctxt: htmlParserCtxtPtr,
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if fd < 0 as std::ffi::c_int {
        return 0 as htmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    htmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as htmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt as xmlParserCtxtPtr, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "7138:1"]
pub unsafe extern "C" fn htmlCtxtReadIO(
    mut ctxt: htmlParserCtxtPtr,
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> htmlDocPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut stream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if ioread.is_none() {
        return 0 as htmlDocPtr;
    }
    if ctxt.is_null() {
        return 0 as htmlDocPtr;
    }
    xmlInitParser();
    htmlCtxtReset(ctxt);
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as htmlDocPtr;
    }
    stream = xmlNewIOInputStream(ctxt as xmlParserCtxtPtr, input, XML_CHAR_ENCODING_NONE);
    if stream.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as htmlDocPtr;
    }
    inputPush(ctxt as xmlParserCtxtPtr, stream);
    return htmlDoRead(ctxt, URL, encoding, options, 1 as std::ffi::c_int);
}
