use ::libc;
#[c2rust::header_src = "internal:0"]
pub mod internal {
    #[c2rust::src_loc = "0:0"]
    pub type __builtin_va_list = [__va_list_tag; 1];
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "0:0"]
    pub struct __va_list_tag {
        pub gp_offset: std::ffi::c_uint,
        pub fp_offset: std::ffi::c_uint,
        pub overflow_arg_area: *mut std::ffi::c_void,
        pub reg_save_area: *mut std::ffi::c_void,
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stdarg_va_list.h:17"]
pub mod __stdarg_va_list_h {
    #[c2rust::src_loc = "12:1"]
    pub type va_list = __builtin_va_list;
    use super::internal::__builtin_va_list;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:17"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:17"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:21"]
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
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:21"]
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
#[c2rust::header_src = "/usr/include/iconv.h:21"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:21"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/usr/include/stdio.h:17"]
pub mod stdio_h {
    use super::__stddef_size_t_h::size_t;
    use super::internal::__va_list_tag;
    extern "C" {
        #[c2rust::src_loc = "389:1"]
        pub fn vsnprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            __arg: ::core::ffi::VaList,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:20"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "159:1"]
        pub fn strncmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
            __n: size_t,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:21"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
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
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:22"]
pub mod parserInternals_h {
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr};
    extern "C" {
        #[c2rust::src_loc = "636:11"]
        pub fn xmlErrMemory(ctxt: xmlParserCtxtPtr, extra: *const std::ffi::c_char);
    }
}
pub use self::__stdarg_va_list_h::va_list;
pub use self::__stddef_size_t_h::size_t;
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
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc, xmlMallocAtomic, xmlRealloc,
};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
pub use self::internal::{__builtin_va_list, __va_list_tag};
use self::parserInternals_h::xmlErrMemory;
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
use self::stdio_h::vsnprintf;
use self::string_h::{memcpy, strncmp};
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
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlStructuredErrorFunc,
    XML_ERR_ERROR, XML_ERR_FATAL, XML_ERR_NONE, XML_ERR_WARNING,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlstring_h::xmlChar;
#[no_mangle]
#[c2rust::src_loc = "40:1"]
pub unsafe extern "C" fn xmlStrndup(
    mut cur: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null() || len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ret = xmlMallocAtomic.expect("non-null function pointer")(
        ((len + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlErrMemory(0 as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    memcpy(
        ret as *mut std::ffi::c_void,
        cur as *const std::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    *ret.offset(len as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "65:1"]
pub unsafe extern "C" fn xmlStrdup(mut cur: *const xmlChar) -> *mut xmlChar {
    let mut p: *const xmlChar = cur;
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    while *p as std::ffi::c_int != 0 as std::ffi::c_int {
        p = p.offset(1);
        p;
    }
    return xmlStrndup(
        cur,
        p.offset_from(cur) as std::ffi::c_long as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "84:1"]
pub unsafe extern "C" fn xmlCharStrndup(
    mut cur: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut i: std::ffi::c_int = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null() || len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ret = xmlMallocAtomic.expect("non-null function pointer")(
        ((len + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlErrMemory(0 as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    i = 0 as std::ffi::c_int;
    while i < len {
        *ret.offset(i as isize) = *cur.offset(i as isize) as xmlChar;
        if *ret.offset(i as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
            return ret;
        }
        i += 1;
        i;
    }
    *ret.offset(len as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "112:1"]
pub unsafe extern "C" fn xmlCharStrdup(mut cur: *const std::ffi::c_char) -> *mut xmlChar {
    let mut p: *const std::ffi::c_char = cur;
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    while *p as std::ffi::c_int != '\0' as i32 {
        p = p.offset(1);
        p;
    }
    return xmlCharStrndup(
        cur,
        p.offset_from(cur) as std::ffi::c_long as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "131:1"]
pub unsafe extern "C" fn xmlStrcmp(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    if str1 == str2 {
        return 0 as std::ffi::c_int;
    }
    if str1.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if str2.is_null() {
        return 1 as std::ffi::c_int;
    }
    loop {
        let fresh0 = str1;
        str1 = str1.offset(1);
        tmp = *fresh0 as std::ffi::c_int - *str2 as std::ffi::c_int;
        if tmp != 0 as std::ffi::c_int {
            return tmp;
        }
        let fresh1 = str2;
        str2 = str2.offset(1);
        if !(*fresh1 as std::ffi::c_int != 0 as std::ffi::c_int) {
            break;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "156:1"]
pub unsafe extern "C" fn xmlStrEqual(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) -> std::ffi::c_int {
    if str1 == str2 {
        return 1 as std::ffi::c_int;
    }
    if str1.is_null() {
        return 0 as std::ffi::c_int;
    }
    if str2.is_null() {
        return 0 as std::ffi::c_int;
    }
    loop {
        let fresh2 = str1;
        str1 = str1.offset(1);
        if *fresh2 as std::ffi::c_int != *str2 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        let fresh3 = str2;
        str2 = str2.offset(1);
        if !(*fresh3 != 0) {
            break;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "178:1"]
pub unsafe extern "C" fn xmlStrQEqual(
    mut pref: *const xmlChar,
    mut name: *const xmlChar,
    mut str: *const xmlChar,
) -> std::ffi::c_int {
    if pref.is_null() {
        return xmlStrEqual(name, str);
    }
    if name.is_null() {
        return 0 as std::ffi::c_int;
    }
    if str.is_null() {
        return 0 as std::ffi::c_int;
    }
    loop {
        let fresh4 = pref;
        pref = pref.offset(1);
        if *fresh4 as std::ffi::c_int != *str as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        let fresh5 = str;
        str = str.offset(1);
        if !(*fresh5 as std::ffi::c_int != 0 && *pref as std::ffi::c_int != 0) {
            break;
        }
    }
    let fresh6 = str;
    str = str.offset(1);
    if *fresh6 as std::ffi::c_int != ':' as i32 {
        return 0 as std::ffi::c_int;
    }
    loop {
        let fresh7 = name;
        name = name.offset(1);
        if *fresh7 as std::ffi::c_int != *str as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        let fresh8 = str;
        str = str.offset(1);
        if !(*fresh8 != 0) {
            break;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "205:1"]
pub unsafe extern "C" fn xmlStrncmp(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    if len <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if str1 == str2 {
        return 0 as std::ffi::c_int;
    }
    if str1.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if str2.is_null() {
        return 1 as std::ffi::c_int;
    }
    tmp = strncmp(
        str1 as *const std::ffi::c_char,
        str2 as *const std::ffi::c_char,
        len as size_t,
    );
    return tmp;
}
#[c2rust::src_loc = "225:22"]
static mut casemap: [xmlChar; 256] = [
    0 as std::ffi::c_int as xmlChar,
    0x1 as std::ffi::c_int as xmlChar,
    0x2 as std::ffi::c_int as xmlChar,
    0x3 as std::ffi::c_int as xmlChar,
    0x4 as std::ffi::c_int as xmlChar,
    0x5 as std::ffi::c_int as xmlChar,
    0x6 as std::ffi::c_int as xmlChar,
    0x7 as std::ffi::c_int as xmlChar,
    0x8 as std::ffi::c_int as xmlChar,
    0x9 as std::ffi::c_int as xmlChar,
    0xa as std::ffi::c_int as xmlChar,
    0xb as std::ffi::c_int as xmlChar,
    0xc as std::ffi::c_int as xmlChar,
    0xd as std::ffi::c_int as xmlChar,
    0xe as std::ffi::c_int as xmlChar,
    0xf as std::ffi::c_int as xmlChar,
    0x10 as std::ffi::c_int as xmlChar,
    0x11 as std::ffi::c_int as xmlChar,
    0x12 as std::ffi::c_int as xmlChar,
    0x13 as std::ffi::c_int as xmlChar,
    0x14 as std::ffi::c_int as xmlChar,
    0x15 as std::ffi::c_int as xmlChar,
    0x16 as std::ffi::c_int as xmlChar,
    0x17 as std::ffi::c_int as xmlChar,
    0x18 as std::ffi::c_int as xmlChar,
    0x19 as std::ffi::c_int as xmlChar,
    0x1a as std::ffi::c_int as xmlChar,
    0x1b as std::ffi::c_int as xmlChar,
    0x1c as std::ffi::c_int as xmlChar,
    0x1d as std::ffi::c_int as xmlChar,
    0x1e as std::ffi::c_int as xmlChar,
    0x1f as std::ffi::c_int as xmlChar,
    0x20 as std::ffi::c_int as xmlChar,
    0x21 as std::ffi::c_int as xmlChar,
    0x22 as std::ffi::c_int as xmlChar,
    0x23 as std::ffi::c_int as xmlChar,
    0x24 as std::ffi::c_int as xmlChar,
    0x25 as std::ffi::c_int as xmlChar,
    0x26 as std::ffi::c_int as xmlChar,
    0x27 as std::ffi::c_int as xmlChar,
    0x28 as std::ffi::c_int as xmlChar,
    0x29 as std::ffi::c_int as xmlChar,
    0x2a as std::ffi::c_int as xmlChar,
    0x2b as std::ffi::c_int as xmlChar,
    0x2c as std::ffi::c_int as xmlChar,
    0x2d as std::ffi::c_int as xmlChar,
    0x2e as std::ffi::c_int as xmlChar,
    0x2f as std::ffi::c_int as xmlChar,
    0x30 as std::ffi::c_int as xmlChar,
    0x31 as std::ffi::c_int as xmlChar,
    0x32 as std::ffi::c_int as xmlChar,
    0x33 as std::ffi::c_int as xmlChar,
    0x34 as std::ffi::c_int as xmlChar,
    0x35 as std::ffi::c_int as xmlChar,
    0x36 as std::ffi::c_int as xmlChar,
    0x37 as std::ffi::c_int as xmlChar,
    0x38 as std::ffi::c_int as xmlChar,
    0x39 as std::ffi::c_int as xmlChar,
    0x3a as std::ffi::c_int as xmlChar,
    0x3b as std::ffi::c_int as xmlChar,
    0x3c as std::ffi::c_int as xmlChar,
    0x3d as std::ffi::c_int as xmlChar,
    0x3e as std::ffi::c_int as xmlChar,
    0x3f as std::ffi::c_int as xmlChar,
    0x40 as std::ffi::c_int as xmlChar,
    0x61 as std::ffi::c_int as xmlChar,
    0x62 as std::ffi::c_int as xmlChar,
    0x63 as std::ffi::c_int as xmlChar,
    0x64 as std::ffi::c_int as xmlChar,
    0x65 as std::ffi::c_int as xmlChar,
    0x66 as std::ffi::c_int as xmlChar,
    0x67 as std::ffi::c_int as xmlChar,
    0x68 as std::ffi::c_int as xmlChar,
    0x69 as std::ffi::c_int as xmlChar,
    0x6a as std::ffi::c_int as xmlChar,
    0x6b as std::ffi::c_int as xmlChar,
    0x6c as std::ffi::c_int as xmlChar,
    0x6d as std::ffi::c_int as xmlChar,
    0x6e as std::ffi::c_int as xmlChar,
    0x6f as std::ffi::c_int as xmlChar,
    0x70 as std::ffi::c_int as xmlChar,
    0x71 as std::ffi::c_int as xmlChar,
    0x72 as std::ffi::c_int as xmlChar,
    0x73 as std::ffi::c_int as xmlChar,
    0x74 as std::ffi::c_int as xmlChar,
    0x75 as std::ffi::c_int as xmlChar,
    0x76 as std::ffi::c_int as xmlChar,
    0x77 as std::ffi::c_int as xmlChar,
    0x78 as std::ffi::c_int as xmlChar,
    0x79 as std::ffi::c_int as xmlChar,
    0x7a as std::ffi::c_int as xmlChar,
    0x7b as std::ffi::c_int as xmlChar,
    0x5c as std::ffi::c_int as xmlChar,
    0x5d as std::ffi::c_int as xmlChar,
    0x5e as std::ffi::c_int as xmlChar,
    0x5f as std::ffi::c_int as xmlChar,
    0x60 as std::ffi::c_int as xmlChar,
    0x61 as std::ffi::c_int as xmlChar,
    0x62 as std::ffi::c_int as xmlChar,
    0x63 as std::ffi::c_int as xmlChar,
    0x64 as std::ffi::c_int as xmlChar,
    0x65 as std::ffi::c_int as xmlChar,
    0x66 as std::ffi::c_int as xmlChar,
    0x67 as std::ffi::c_int as xmlChar,
    0x68 as std::ffi::c_int as xmlChar,
    0x69 as std::ffi::c_int as xmlChar,
    0x6a as std::ffi::c_int as xmlChar,
    0x6b as std::ffi::c_int as xmlChar,
    0x6c as std::ffi::c_int as xmlChar,
    0x6d as std::ffi::c_int as xmlChar,
    0x6e as std::ffi::c_int as xmlChar,
    0x6f as std::ffi::c_int as xmlChar,
    0x70 as std::ffi::c_int as xmlChar,
    0x71 as std::ffi::c_int as xmlChar,
    0x72 as std::ffi::c_int as xmlChar,
    0x73 as std::ffi::c_int as xmlChar,
    0x74 as std::ffi::c_int as xmlChar,
    0x75 as std::ffi::c_int as xmlChar,
    0x76 as std::ffi::c_int as xmlChar,
    0x77 as std::ffi::c_int as xmlChar,
    0x78 as std::ffi::c_int as xmlChar,
    0x79 as std::ffi::c_int as xmlChar,
    0x7a as std::ffi::c_int as xmlChar,
    0x7b as std::ffi::c_int as xmlChar,
    0x7c as std::ffi::c_int as xmlChar,
    0x7d as std::ffi::c_int as xmlChar,
    0x7e as std::ffi::c_int as xmlChar,
    0x7f as std::ffi::c_int as xmlChar,
    0x80 as std::ffi::c_int as xmlChar,
    0x81 as std::ffi::c_int as xmlChar,
    0x82 as std::ffi::c_int as xmlChar,
    0x83 as std::ffi::c_int as xmlChar,
    0x84 as std::ffi::c_int as xmlChar,
    0x85 as std::ffi::c_int as xmlChar,
    0x86 as std::ffi::c_int as xmlChar,
    0x87 as std::ffi::c_int as xmlChar,
    0x88 as std::ffi::c_int as xmlChar,
    0x89 as std::ffi::c_int as xmlChar,
    0x8a as std::ffi::c_int as xmlChar,
    0x8b as std::ffi::c_int as xmlChar,
    0x8c as std::ffi::c_int as xmlChar,
    0x8d as std::ffi::c_int as xmlChar,
    0x8e as std::ffi::c_int as xmlChar,
    0x8f as std::ffi::c_int as xmlChar,
    0x90 as std::ffi::c_int as xmlChar,
    0x91 as std::ffi::c_int as xmlChar,
    0x92 as std::ffi::c_int as xmlChar,
    0x93 as std::ffi::c_int as xmlChar,
    0x94 as std::ffi::c_int as xmlChar,
    0x95 as std::ffi::c_int as xmlChar,
    0x96 as std::ffi::c_int as xmlChar,
    0x97 as std::ffi::c_int as xmlChar,
    0x98 as std::ffi::c_int as xmlChar,
    0x99 as std::ffi::c_int as xmlChar,
    0x9a as std::ffi::c_int as xmlChar,
    0x9b as std::ffi::c_int as xmlChar,
    0x9c as std::ffi::c_int as xmlChar,
    0x9d as std::ffi::c_int as xmlChar,
    0x9e as std::ffi::c_int as xmlChar,
    0x9f as std::ffi::c_int as xmlChar,
    0xa0 as std::ffi::c_int as xmlChar,
    0xa1 as std::ffi::c_int as xmlChar,
    0xa2 as std::ffi::c_int as xmlChar,
    0xa3 as std::ffi::c_int as xmlChar,
    0xa4 as std::ffi::c_int as xmlChar,
    0xa5 as std::ffi::c_int as xmlChar,
    0xa6 as std::ffi::c_int as xmlChar,
    0xa7 as std::ffi::c_int as xmlChar,
    0xa8 as std::ffi::c_int as xmlChar,
    0xa9 as std::ffi::c_int as xmlChar,
    0xaa as std::ffi::c_int as xmlChar,
    0xab as std::ffi::c_int as xmlChar,
    0xac as std::ffi::c_int as xmlChar,
    0xad as std::ffi::c_int as xmlChar,
    0xae as std::ffi::c_int as xmlChar,
    0xaf as std::ffi::c_int as xmlChar,
    0xb0 as std::ffi::c_int as xmlChar,
    0xb1 as std::ffi::c_int as xmlChar,
    0xb2 as std::ffi::c_int as xmlChar,
    0xb3 as std::ffi::c_int as xmlChar,
    0xb4 as std::ffi::c_int as xmlChar,
    0xb5 as std::ffi::c_int as xmlChar,
    0xb6 as std::ffi::c_int as xmlChar,
    0xb7 as std::ffi::c_int as xmlChar,
    0xb8 as std::ffi::c_int as xmlChar,
    0xb9 as std::ffi::c_int as xmlChar,
    0xba as std::ffi::c_int as xmlChar,
    0xbb as std::ffi::c_int as xmlChar,
    0xbc as std::ffi::c_int as xmlChar,
    0xbd as std::ffi::c_int as xmlChar,
    0xbe as std::ffi::c_int as xmlChar,
    0xbf as std::ffi::c_int as xmlChar,
    0xc0 as std::ffi::c_int as xmlChar,
    0xc1 as std::ffi::c_int as xmlChar,
    0xc2 as std::ffi::c_int as xmlChar,
    0xc3 as std::ffi::c_int as xmlChar,
    0xc4 as std::ffi::c_int as xmlChar,
    0xc5 as std::ffi::c_int as xmlChar,
    0xc6 as std::ffi::c_int as xmlChar,
    0xc7 as std::ffi::c_int as xmlChar,
    0xc8 as std::ffi::c_int as xmlChar,
    0xc9 as std::ffi::c_int as xmlChar,
    0xca as std::ffi::c_int as xmlChar,
    0xcb as std::ffi::c_int as xmlChar,
    0xcc as std::ffi::c_int as xmlChar,
    0xcd as std::ffi::c_int as xmlChar,
    0xce as std::ffi::c_int as xmlChar,
    0xcf as std::ffi::c_int as xmlChar,
    0xd0 as std::ffi::c_int as xmlChar,
    0xd1 as std::ffi::c_int as xmlChar,
    0xd2 as std::ffi::c_int as xmlChar,
    0xd3 as std::ffi::c_int as xmlChar,
    0xd4 as std::ffi::c_int as xmlChar,
    0xd5 as std::ffi::c_int as xmlChar,
    0xd6 as std::ffi::c_int as xmlChar,
    0xd7 as std::ffi::c_int as xmlChar,
    0xd8 as std::ffi::c_int as xmlChar,
    0xd9 as std::ffi::c_int as xmlChar,
    0xda as std::ffi::c_int as xmlChar,
    0xdb as std::ffi::c_int as xmlChar,
    0xdc as std::ffi::c_int as xmlChar,
    0xdd as std::ffi::c_int as xmlChar,
    0xde as std::ffi::c_int as xmlChar,
    0xdf as std::ffi::c_int as xmlChar,
    0xe0 as std::ffi::c_int as xmlChar,
    0xe1 as std::ffi::c_int as xmlChar,
    0xe2 as std::ffi::c_int as xmlChar,
    0xe3 as std::ffi::c_int as xmlChar,
    0xe4 as std::ffi::c_int as xmlChar,
    0xe5 as std::ffi::c_int as xmlChar,
    0xe6 as std::ffi::c_int as xmlChar,
    0xe7 as std::ffi::c_int as xmlChar,
    0xe8 as std::ffi::c_int as xmlChar,
    0xe9 as std::ffi::c_int as xmlChar,
    0xea as std::ffi::c_int as xmlChar,
    0xeb as std::ffi::c_int as xmlChar,
    0xec as std::ffi::c_int as xmlChar,
    0xed as std::ffi::c_int as xmlChar,
    0xee as std::ffi::c_int as xmlChar,
    0xef as std::ffi::c_int as xmlChar,
    0xf0 as std::ffi::c_int as xmlChar,
    0xf1 as std::ffi::c_int as xmlChar,
    0xf2 as std::ffi::c_int as xmlChar,
    0xf3 as std::ffi::c_int as xmlChar,
    0xf4 as std::ffi::c_int as xmlChar,
    0xf5 as std::ffi::c_int as xmlChar,
    0xf6 as std::ffi::c_int as xmlChar,
    0xf7 as std::ffi::c_int as xmlChar,
    0xf8 as std::ffi::c_int as xmlChar,
    0xf9 as std::ffi::c_int as xmlChar,
    0xfa as std::ffi::c_int as xmlChar,
    0xfb as std::ffi::c_int as xmlChar,
    0xfc as std::ffi::c_int as xmlChar,
    0xfd as std::ffi::c_int as xmlChar,
    0xfe as std::ffi::c_int as xmlChar,
    0xff as std::ffi::c_int as xmlChar,
];
#[no_mangle]
#[c2rust::src_loc = "270:1"]
pub unsafe extern "C" fn xmlStrcasecmp(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    if str1 == str2 {
        return 0 as std::ffi::c_int;
    }
    if str1.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if str2.is_null() {
        return 1 as std::ffi::c_int;
    }
    loop {
        let fresh9 = str1;
        str1 = str1.offset(1);
        tmp = casemap[*fresh9 as usize] as std::ffi::c_int
            - casemap[*str2 as usize] as std::ffi::c_int;
        if tmp != 0 as std::ffi::c_int {
            return tmp;
        }
        let fresh10 = str2;
        str2 = str2.offset(1);
        if !(*fresh10 as std::ffi::c_int != 0 as std::ffi::c_int) {
            break;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "295:1"]
pub unsafe extern "C" fn xmlStrncasecmp(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    if len <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if str1 == str2 {
        return 0 as std::ffi::c_int;
    }
    if str1.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if str2.is_null() {
        return 1 as std::ffi::c_int;
    }
    loop {
        let fresh11 = str1;
        str1 = str1.offset(1);
        tmp = casemap[*fresh11 as usize] as std::ffi::c_int
            - casemap[*str2 as usize] as std::ffi::c_int;
        if tmp != 0 as std::ffi::c_int || {
            len -= 1;
            len == 0 as std::ffi::c_int
        } {
            return tmp;
        }
        let fresh12 = str2;
        str2 = str2.offset(1);
        if !(*fresh12 as std::ffi::c_int != 0 as std::ffi::c_int) {
            break;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "320:1"]
pub unsafe extern "C" fn xmlStrchr(mut str: *const xmlChar, mut val: xmlChar) -> *const xmlChar {
    if str.is_null() {
        return 0 as *const xmlChar;
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        if *str as std::ffi::c_int == val as std::ffi::c_int {
            return str as *mut xmlChar;
        }
        str = str.offset(1);
        str;
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "340:1"]
pub unsafe extern "C" fn xmlStrstr(
    mut str: *const xmlChar,
    mut val: *const xmlChar,
) -> *const xmlChar {
    let mut n: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *const xmlChar;
    }
    if val.is_null() {
        return 0 as *const xmlChar;
    }
    n = xmlStrlen(val);
    if n == 0 as std::ffi::c_int {
        return str;
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        if *str as std::ffi::c_int == *val as std::ffi::c_int {
            if xmlStrncmp(str, val, n) == 0 {
                return str;
            }
        }
        str = str.offset(1);
        str;
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "368:1"]
pub unsafe extern "C" fn xmlStrcasestr(
    mut str: *const xmlChar,
    mut val: *const xmlChar,
) -> *const xmlChar {
    let mut n: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *const xmlChar;
    }
    if val.is_null() {
        return 0 as *const xmlChar;
    }
    n = xmlStrlen(val);
    if n == 0 as std::ffi::c_int {
        return str;
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        if casemap[*str as usize] as std::ffi::c_int == casemap[*val as usize] as std::ffi::c_int {
            if xmlStrncasecmp(str, val, n) == 0 {
                return str;
            }
        }
        str = str.offset(1);
        str;
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "396:1"]
pub unsafe extern "C" fn xmlStrsub(
    mut str: *const xmlChar,
    mut start: std::ffi::c_int,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut i: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *mut xmlChar;
    }
    if start < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    if len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    i = 0 as std::ffi::c_int;
    while i < start {
        if *str as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as *mut xmlChar;
        }
        str = str.offset(1);
        str;
        i += 1;
        i;
    }
    if *str as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    return xmlStrndup(str, len);
}
#[no_mangle]
#[c2rust::src_loc = "421:1"]
pub unsafe extern "C" fn xmlStrlen(mut str: *const xmlChar) -> std::ffi::c_int {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    if str.is_null() {
        return 0 as std::ffi::c_int;
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        str = str.offset(1);
        str;
        len += 1;
        len;
    }
    return len;
}
#[no_mangle]
#[c2rust::src_loc = "447:1"]
pub unsafe extern "C" fn xmlStrncat(
    mut cur: *mut xmlChar,
    mut add: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut size: std::ffi::c_int = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if add.is_null() || len == 0 as std::ffi::c_int {
        return cur;
    }
    if len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    if cur.is_null() {
        return xmlStrndup(add, len);
    }
    size = xmlStrlen(cur);
    if size < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ret = xmlRealloc.expect("non-null function pointer")(
        cur as *mut std::ffi::c_void,
        ((size + len + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlErrMemory(0 as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
        return cur;
    }
    memcpy(
        &mut *ret.offset(size as isize) as *mut xmlChar as *mut std::ffi::c_void,
        add as *const std::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    *ret.offset((size + len) as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "484:1"]
pub unsafe extern "C" fn xmlStrncatNew(
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut size: std::ffi::c_int = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if len < 0 as std::ffi::c_int {
        len = xmlStrlen(str2);
        if len < 0 as std::ffi::c_int {
            return 0 as *mut xmlChar;
        }
    }
    if str2.is_null() || len == 0 as std::ffi::c_int {
        return xmlStrdup(str1);
    }
    if str1.is_null() {
        return xmlStrndup(str2, len);
    }
    size = xmlStrlen(str1);
    if size < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ((size + len + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlErrMemory(0 as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
        return xmlStrndup(str1, size);
    }
    memcpy(
        ret as *mut std::ffi::c_void,
        str1 as *const std::ffi::c_void,
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    memcpy(
        &mut *ret.offset(size as isize) as *mut xmlChar as *mut std::ffi::c_void,
        str2 as *const std::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    *ret.offset((size + len) as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "525:1"]
pub unsafe extern "C" fn xmlStrcat(mut cur: *mut xmlChar, mut add: *const xmlChar) -> *mut xmlChar {
    let mut p: *const xmlChar = add;
    if add.is_null() {
        return cur;
    }
    if cur.is_null() {
        return xmlStrdup(add);
    }
    while *p as std::ffi::c_int != 0 as std::ffi::c_int {
        p = p.offset(1);
        p;
    }
    return xmlStrncat(
        cur,
        add,
        p.offset_from(add) as std::ffi::c_long as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "548:1"]
pub unsafe extern "C" fn xmlStrPrintf(
    mut buf: *mut xmlChar,
    mut len: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) -> std::ffi::c_int {
    let mut args_0: ::core::ffi::VaListImpl;
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() || msg.is_null() {
        return -(1 as std::ffi::c_int);
    }
    args_0 = args.clone();
    ret = vsnprintf(
        buf as *mut std::ffi::c_char,
        len as size_t,
        msg,
        args_0.as_va_list(),
    );
    *buf.offset((len - 1 as std::ffi::c_int) as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "576:1"]
pub unsafe extern "C" fn xmlStrVPrintf(
    mut buf: *mut xmlChar,
    mut len: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() || msg.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = vsnprintf(
        buf as *mut std::ffi::c_char,
        len as size_t,
        msg,
        ap.as_va_list() as ::core::ffi::VaList,
    );
    *buf.offset((len - 1 as std::ffi::c_int) as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "614:1"]
pub unsafe extern "C" fn xmlUTF8Size(mut utf: *const xmlChar) -> std::ffi::c_int {
    let mut mask: xmlChar = 0;
    let mut len: std::ffi::c_int = 0;
    if utf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*utf as std::ffi::c_int) < 0x80 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if *utf as std::ffi::c_int & 0x40 as std::ffi::c_int == 0 {
        return -(1 as std::ffi::c_int);
    }
    len = 2 as std::ffi::c_int;
    mask = 0x20 as xmlChar;
    while mask as std::ffi::c_int != 0 as std::ffi::c_int {
        if *utf as std::ffi::c_int & mask as std::ffi::c_int == 0 {
            return len;
        }
        len += 1;
        len;
        mask = (mask as std::ffi::c_int >> 1 as std::ffi::c_int) as xmlChar;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "645:1"]
pub unsafe extern "C" fn xmlUTF8Charcmp(
    mut utf1: *const xmlChar,
    mut utf2: *const xmlChar,
) -> std::ffi::c_int {
    if utf1.is_null() {
        if utf2.is_null() {
            return 0 as std::ffi::c_int;
        }
        return -(1 as std::ffi::c_int);
    }
    return xmlStrncmp(utf1, utf2, xmlUTF8Size(utf1));
}
#[no_mangle]
#[c2rust::src_loc = "665:1"]
pub unsafe extern "C" fn xmlUTF8Strlen(mut utf: *const xmlChar) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if utf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while *utf as std::ffi::c_int != 0 as std::ffi::c_int {
        if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int & 0x80 as std::ffi::c_int
            != 0
        {
            if *utf.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
            {
                return -(1 as std::ffi::c_int);
            }
            if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                & 0xe0 as std::ffi::c_int
                == 0xe0 as std::ffi::c_int
            {
                if *utf.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
                {
                    return -(1 as std::ffi::c_int);
                }
                if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xf0 as std::ffi::c_int
                    == 0xf0 as std::ffi::c_int
                {
                    if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xf8 as std::ffi::c_int
                        != 0xf0 as std::ffi::c_int
                        || *utf.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0xc0 as std::ffi::c_int
                            != 0x80 as std::ffi::c_int
                    {
                        return -(1 as std::ffi::c_int);
                    }
                    utf = utf.offset(4 as std::ffi::c_int as isize);
                } else {
                    utf = utf.offset(3 as std::ffi::c_int as isize);
                }
            } else {
                utf = utf.offset(2 as std::ffi::c_int as isize);
            }
        } else {
            utf = utf.offset(1);
            utf;
        }
        ret += 1;
        ret;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "709:1"]
pub unsafe extern "C" fn xmlGetUTF8Char(
    mut utf: *const std::ffi::c_uchar,
    mut len: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut c: std::ffi::c_uint = 0;
    if !utf.is_null() {
        if !len.is_null() {
            if !(*len < 1 as std::ffi::c_int) {
                c = *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint;
                if c & 0x80 as std::ffi::c_uint != 0 {
                    if *len < 2 as std::ffi::c_int {
                        current_block = 1678713031267278395;
                    } else if *utf.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xc0 as std::ffi::c_int
                        != 0x80 as std::ffi::c_int
                    {
                        current_block = 1678713031267278395;
                    } else if c & 0xe0 as std::ffi::c_uint == 0xe0 as std::ffi::c_uint {
                        if *len < 3 as std::ffi::c_int {
                            current_block = 1678713031267278395;
                        } else if *utf.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0xc0 as std::ffi::c_int
                            != 0x80 as std::ffi::c_int
                        {
                            current_block = 1678713031267278395;
                        } else if c & 0xf0 as std::ffi::c_uint == 0xf0 as std::ffi::c_uint {
                            if *len < 4 as std::ffi::c_int {
                                current_block = 1678713031267278395;
                            } else if c & 0xf8 as std::ffi::c_uint != 0xf0 as std::ffi::c_uint
                                || *utf.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                                    & 0xc0 as std::ffi::c_int
                                    != 0x80 as std::ffi::c_int
                            {
                                current_block = 1678713031267278395;
                            } else {
                                *len = 4 as std::ffi::c_int;
                                c = ((*utf.offset(0 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    & 0x7 as std::ffi::c_int)
                                    << 18 as std::ffi::c_int)
                                    as std::ffi::c_uint;
                                c |= ((*utf.offset(1 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    & 0x3f as std::ffi::c_int)
                                    << 12 as std::ffi::c_int)
                                    as std::ffi::c_uint;
                                c |= ((*utf.offset(2 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    & 0x3f as std::ffi::c_int)
                                    << 6 as std::ffi::c_int)
                                    as std::ffi::c_uint;
                                c |= (*utf.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                                    & 0x3f as std::ffi::c_int)
                                    as std::ffi::c_uint;
                                current_block = 2719512138335094285;
                            }
                        } else {
                            *len = 3 as std::ffi::c_int;
                            c = ((*utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0xf as std::ffi::c_int)
                                << 12 as std::ffi::c_int)
                                as std::ffi::c_uint;
                            c |= ((*utf.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x3f as std::ffi::c_int)
                                << 6 as std::ffi::c_int)
                                as std::ffi::c_uint;
                            c |= (*utf.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                & 0x3f as std::ffi::c_int)
                                as std::ffi::c_uint;
                            current_block = 2719512138335094285;
                        }
                    } else {
                        *len = 2 as std::ffi::c_int;
                        c = ((*utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x1f as std::ffi::c_int)
                            << 6 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        c |= (*utf.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            as std::ffi::c_uint;
                        current_block = 2719512138335094285;
                    }
                } else {
                    *len = 1 as std::ffi::c_int;
                    current_block = 2719512138335094285;
                }
                match current_block {
                    1678713031267278395 => {}
                    _ => return c as std::ffi::c_int,
                }
            }
        }
    }
    if !len.is_null() {
        *len = 0 as std::ffi::c_int;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "780:1"]
pub unsafe extern "C" fn xmlCheckUTF8(mut utf: *const std::ffi::c_uchar) -> std::ffi::c_int {
    let mut ix: std::ffi::c_int = 0;
    let mut c: std::ffi::c_uchar = 0;
    if utf.is_null() {
        return 0 as std::ffi::c_int;
    }
    ix = 0 as std::ffi::c_int;
    loop {
        c = *utf.offset(ix as isize);
        if !(c != 0) {
            break;
        }
        if c as std::ffi::c_int & 0x80 as std::ffi::c_int == 0 as std::ffi::c_int {
            ix += 1;
            ix;
        } else if c as std::ffi::c_int & 0xe0 as std::ffi::c_int == 0xc0 as std::ffi::c_int {
            if *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
            {
                return 0 as std::ffi::c_int;
            }
            ix += 2 as std::ffi::c_int;
        } else if c as std::ffi::c_int & 0xf0 as std::ffi::c_int == 0xe0 as std::ffi::c_int {
            if *utf.offset((ix + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
                || *utf.offset((ix + 2 as std::ffi::c_int) as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
            {
                return 0 as std::ffi::c_int;
            }
            ix += 3 as std::ffi::c_int;
        } else if c as std::ffi::c_int & 0xf8 as std::ffi::c_int == 0xf0 as std::ffi::c_int {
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
                return 0 as std::ffi::c_int;
            }
            ix += 4 as std::ffi::c_int;
        } else {
            return 0 as std::ffi::c_int;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "832:1"]
pub unsafe extern "C" fn xmlUTF8Strsize(
    mut utf: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ptr: *const xmlChar = utf;
    let mut ch: xmlChar = 0;
    if utf.is_null() {
        return 0 as std::ffi::c_int;
    }
    if len <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    loop {
        let fresh13 = len;
        len = len - 1;
        if !(fresh13 > 0 as std::ffi::c_int) {
            break;
        }
        if *ptr == 0 {
            break;
        }
        let fresh14 = ptr;
        ptr = ptr.offset(1);
        ch = *fresh14;
        if ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
            loop {
                ch = ((ch as std::ffi::c_int) << 1 as std::ffi::c_int) as xmlChar;
                if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                    break;
                }
                if *ptr as std::ffi::c_int == 0 as std::ffi::c_int {
                    break;
                }
                ptr = ptr.offset(1);
                ptr;
            }
        }
    }
    return ptr.offset_from(utf) as std::ffi::c_long as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "865:1"]
pub unsafe extern "C" fn xmlUTF8Strndup(
    mut utf: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut i: std::ffi::c_int = 0;
    if utf.is_null() || len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    i = xmlUTF8Strsize(utf, len);
    ret = xmlMallocAtomic.expect("non-null function pointer")(
        ((i + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"malloc of %ld byte failed\n\0" as *const u8 as *const std::ffi::c_char,
            (len + 1 as std::ffi::c_int) as std::ffi::c_long
                * ::core::mem::size_of::<xmlChar>() as std::ffi::c_long,
        );
        return 0 as *mut xmlChar;
    }
    memcpy(
        ret as *mut std::ffi::c_void,
        utf as *const std::ffi::c_void,
        (i as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    *ret.offset(i as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "894:1"]
pub unsafe extern "C" fn xmlUTF8Strpos(
    mut utf: *const xmlChar,
    mut pos: std::ffi::c_int,
) -> *const xmlChar {
    let mut ch: xmlChar = 0;
    if utf.is_null() {
        return 0 as *const xmlChar;
    }
    if pos < 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    loop {
        let fresh15 = pos;
        pos = pos - 1;
        if !(fresh15 != 0) {
            break;
        }
        let fresh16 = utf;
        utf = utf.offset(1);
        ch = *fresh16;
        if ch as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as *const xmlChar;
        }
        if ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
            if ch as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0xc0 as std::ffi::c_int {
                return 0 as *const xmlChar;
            }
            loop {
                ch = ((ch as std::ffi::c_int) << 1 as std::ffi::c_int) as xmlChar;
                if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                    break;
                }
                let fresh17 = utf;
                utf = utf.offset(1);
                if *fresh17 as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0x80 as std::ffi::c_int
                {
                    return 0 as *const xmlChar;
                }
            }
        }
    }
    return utf as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "926:1"]
pub unsafe extern "C" fn xmlUTF8Strloc(
    mut utf: *const xmlChar,
    mut utfchar: *const xmlChar,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut size: std::ffi::c_int = 0;
    let mut ch: xmlChar = 0;
    if utf.is_null() || utfchar.is_null() {
        return -(1 as std::ffi::c_int);
    }
    size = xmlUTF8Strsize(utfchar, 1 as std::ffi::c_int);
    i = 0 as std::ffi::c_int;
    loop {
        ch = *utf;
        if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
            break;
        }
        if xmlStrncmp(utf, utfchar, size) == 0 as std::ffi::c_int {
            return i;
        }
        utf = utf.offset(1);
        utf;
        if ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
            if ch as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0xc0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            loop {
                ch = ((ch as std::ffi::c_int) << 1 as std::ffi::c_int) as xmlChar;
                if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                    break;
                }
                let fresh18 = utf;
                utf = utf.offset(1);
                if *fresh18 as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0x80 as std::ffi::c_int
                {
                    return -(1 as std::ffi::c_int);
                }
            }
        }
        i += 1;
        i;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "963:1"]
pub unsafe extern "C" fn xmlUTF8Strsub(
    mut utf: *const xmlChar,
    mut start: std::ffi::c_int,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut i: std::ffi::c_int = 0;
    let mut ch: xmlChar = 0;
    if utf.is_null() {
        return 0 as *mut xmlChar;
    }
    if start < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    if len < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    i = 0 as std::ffi::c_int;
    while i < start {
        let fresh19 = utf;
        utf = utf.offset(1);
        ch = *fresh19;
        if ch as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as *mut xmlChar;
        }
        if ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
            if ch as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0xc0 as std::ffi::c_int {
                return 0 as *mut xmlChar;
            }
            loop {
                ch = ((ch as std::ffi::c_int) << 1 as std::ffi::c_int) as xmlChar;
                if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                    break;
                }
                let fresh20 = utf;
                utf = utf.offset(1);
                if *fresh20 as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0x80 as std::ffi::c_int
                {
                    return 0 as *mut xmlChar;
                }
            }
        }
        i += 1;
        i;
    }
    return xmlUTF8Strndup(utf, len);
}
#[no_mangle]
#[c2rust::src_loc = "1000:1"]
pub unsafe extern "C" fn xmlEscapeFormatString(mut msg: *mut *mut xmlChar) -> *mut xmlChar {
    let mut msgPtr: *mut xmlChar = 0 as *mut xmlChar;
    let mut result: *mut xmlChar = 0 as *mut xmlChar;
    let mut resultPtr: *mut xmlChar = 0 as *mut xmlChar;
    let mut count: size_t = 0 as size_t;
    let mut msgLen: size_t = 0 as size_t;
    let mut resultLen: size_t = 0 as size_t;
    if msg.is_null() || (*msg).is_null() {
        return 0 as *mut xmlChar;
    }
    msgPtr = *msg;
    while *msgPtr as std::ffi::c_int != '\0' as i32 {
        msgLen = msgLen.wrapping_add(1);
        msgLen;
        if *msgPtr as std::ffi::c_int == '%' as i32 {
            count = count.wrapping_add(1);
            count;
        }
        msgPtr = msgPtr.offset(1);
        msgPtr;
    }
    if count == 0 as size_t {
        return *msg;
    }
    resultLen = msgLen.wrapping_add(count).wrapping_add(1 as size_t);
    result = xmlMallocAtomic.expect("non-null function pointer")(
        resultLen.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if result.is_null() {
        xmlFree.expect("non-null function pointer")(*msg as *mut std::ffi::c_void);
        *msg = 0 as *mut xmlChar;
        xmlErrMemory(0 as xmlParserCtxtPtr, 0 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    msgPtr = *msg;
    resultPtr = result;
    while *msgPtr as std::ffi::c_int != '\0' as i32 {
        *resultPtr = *msgPtr;
        if *msgPtr as std::ffi::c_int == '%' as i32 {
            resultPtr = resultPtr.offset(1);
            *resultPtr = '%' as i32 as xmlChar;
        }
        msgPtr = msgPtr.offset(1);
        msgPtr;
        resultPtr = resultPtr.offset(1);
        resultPtr;
    }
    *result.offset(resultLen.wrapping_sub(1 as size_t) as isize) = '\0' as i32 as xmlChar;
    xmlFree.expect("non-null function pointer")(*msg as *mut std::ffi::c_void);
    *msg = result;
    return *msg;
}
