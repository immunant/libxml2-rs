use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:12"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:15"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:15"]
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
    use super::parser_h::{_xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:15"]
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
#[c2rust::header_src = "/usr/include/iconv.h:15"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:15"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:15"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:15"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:15"]
pub mod xmlerror_h {
    extern "C" {
        #[c2rust::src_loc = "875:11"]
        pub fn xmlParserError(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
        #[c2rust::src_loc = "879:11"]
        pub fn xmlParserWarning(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:15"]
pub mod SAX2_h {
    use super::tree_h::{
        xmlElementContent, xmlElementContentPtr, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr,
        xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:11"]
        pub fn xmlSAX2SetDocumentLocator(ctx: *mut std::ffi::c_void, loc: xmlSAXLocatorPtr);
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
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:13"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
use self::dict_h::_xmlDict;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::iconv_h::iconv_t;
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
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttributeType, xmlBuf, xmlBufPtr, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr,
    xmlEnumeration, xmlEnumerationPtr, xmlNs, xmlNsType, xmlParserInput, xmlParserInputBuffer,
    xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT,
    XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE, XML_ELEMENT_CONTENT_OPT,
    XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA, XML_ELEMENT_CONTENT_PLUS,
    XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE,
    XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::xmlIO_h::{_xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback};
use self::xmlerror_h::{xmlParserError, xmlParserWarning};
pub use self::xmlstring_h::xmlChar;
use self::SAX2_h::{
    xmlSAX2AttributeDecl, xmlSAX2CDataBlock, xmlSAX2Characters, xmlSAX2Comment, xmlSAX2ElementDecl,
    xmlSAX2EndDocument, xmlSAX2EndElement, xmlSAX2EntityDecl, xmlSAX2ExternalSubset,
    xmlSAX2GetEntity, xmlSAX2GetParameterEntity, xmlSAX2HasExternalSubset,
    xmlSAX2HasInternalSubset, xmlSAX2IgnorableWhitespace, xmlSAX2InternalSubset,
    xmlSAX2IsStandalone, xmlSAX2NotationDecl, xmlSAX2ProcessingInstruction, xmlSAX2Reference,
    xmlSAX2ResolveEntity, xmlSAX2SetDocumentLocator, xmlSAX2StartDocument, xmlSAX2StartElement,
    xmlSAX2UnparsedEntityDecl,
};
pub use self::__stddef_null_h::NULL;
#[no_mangle]
#[c2rust::src_loc = "41:1"]
pub unsafe extern "C" fn initxmlDefaultSAXHandler(
    mut hdlr: *mut xmlSAXHandlerV1,
    mut warning: std::ffi::c_int,
) {
    if (*hdlr).initialized == 1 as std::ffi::c_uint {
        return;
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset = Some(
        xmlSAX2ExternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as externalSubsetSAXFunc;
    (*hdlr).isStandalone =
        Some(xmlSAX2IsStandalone as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
            as isStandaloneSAXFunc;
    (*hdlr).hasInternalSubset = Some(
        xmlSAX2HasInternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasInternalSubsetSAXFunc;
    (*hdlr).hasExternalSubset = Some(
        xmlSAX2HasExternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasExternalSubsetSAXFunc;
    (*hdlr).resolveEntity = Some(
        xmlSAX2ResolveEntity
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
            ) -> xmlParserInputPtr,
    ) as resolveEntitySAXFunc;
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity = Some(
        xmlSAX2GetParameterEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getParameterEntitySAXFunc;
    (*hdlr).entityDecl = Some(
        xmlSAX2EntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                *const xmlChar,
                *const xmlChar,
                *mut xmlChar,
            ) -> (),
    ) as entityDeclSAXFunc;
    (*hdlr).attributeDecl = Some(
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
    ) as attributeDeclSAXFunc;
    (*hdlr).elementDecl = Some(
        xmlSAX2ElementDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                xmlElementContentPtr,
            ) -> (),
    ) as elementDeclSAXFunc;
    (*hdlr).notationDecl = Some(
        xmlSAX2NotationDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as notationDeclSAXFunc;
    (*hdlr).unparsedEntityDecl = Some(
        xmlSAX2UnparsedEntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as unparsedEntityDeclSAXFunc;
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).startElement = Some(
        xmlSAX2StartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*hdlr).endElement = Some(
        xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    (*hdlr).reference =
        Some(xmlSAX2Reference as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as referenceSAXFunc;
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock = Some(
        xmlSAX2CDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = Some(
        xmlSAX2ProcessingInstruction
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
    ) as processingInstructionSAXFunc;
    if warning == 0 as std::ffi::c_int {
        (*hdlr).warning =
            ::core::mem::transmute::<libc::intptr_t, warningSAXFunc>(NULL as libc::intptr_t);
    } else {
        (*hdlr).warning = Some(
            xmlParserWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
    }
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    (*hdlr).initialized = 1 as std::ffi::c_uint;
}
#[no_mangle]
#[c2rust::src_loc = "90:1"]
pub unsafe extern "C" fn inithtmlDefaultSAXHandler(mut hdlr: *mut xmlSAXHandlerV1) {
    if (*hdlr).initialized == 1 as std::ffi::c_uint {
        return;
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset =
        ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).isStandalone =
        ::core::mem::transmute::<libc::intptr_t, isStandaloneSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).hasInternalSubset =
        ::core::mem::transmute::<libc::intptr_t, hasInternalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).hasExternalSubset =
        ::core::mem::transmute::<libc::intptr_t, hasExternalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).resolveEntity =
        ::core::mem::transmute::<libc::intptr_t, resolveEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity =
        ::core::mem::transmute::<libc::intptr_t, getParameterEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).entityDecl =
        ::core::mem::transmute::<libc::intptr_t, entityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).attributeDecl =
        ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).elementDecl =
        ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).notationDecl =
        ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).unparsedEntityDecl =
        ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).startElement = Some(
        xmlSAX2StartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*hdlr).endElement = Some(
        xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    (*hdlr).reference =
        ::core::mem::transmute::<libc::intptr_t, referenceSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock = Some(
        xmlSAX2CDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2IgnorableWhitespace
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = Some(
        xmlSAX2ProcessingInstruction
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
    ) as processingInstructionSAXFunc;
    (*hdlr).comment =
        Some(xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*hdlr).warning = Some(
        xmlParserWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as warningSAXFunc;
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    (*hdlr).initialized = 1 as std::ffi::c_uint;
}
#[no_mangle]
#[c2rust::src_loc = "137:1"]
pub unsafe extern "C" fn initdocbDefaultSAXHandler(mut hdlr: *mut xmlSAXHandlerV1) {
    if (*hdlr).initialized == 1 as std::ffi::c_uint {
        return;
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset =
        ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).isStandalone =
        Some(xmlSAX2IsStandalone as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
            as isStandaloneSAXFunc;
    (*hdlr).hasInternalSubset = Some(
        xmlSAX2HasInternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasInternalSubsetSAXFunc;
    (*hdlr).hasExternalSubset = Some(
        xmlSAX2HasExternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasExternalSubsetSAXFunc;
    (*hdlr).resolveEntity = Some(
        xmlSAX2ResolveEntity
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
            ) -> xmlParserInputPtr,
    ) as resolveEntitySAXFunc;
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity =
        ::core::mem::transmute::<libc::intptr_t, getParameterEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).entityDecl = Some(
        xmlSAX2EntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                *const xmlChar,
                *const xmlChar,
                *mut xmlChar,
            ) -> (),
    ) as entityDeclSAXFunc;
    (*hdlr).attributeDecl =
        ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).elementDecl =
        ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).notationDecl =
        ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).unparsedEntityDecl =
        ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).startElement = Some(
        xmlSAX2StartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*hdlr).endElement = Some(
        xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    (*hdlr).reference =
        Some(xmlSAX2Reference as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as referenceSAXFunc;
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock =
        ::core::mem::transmute::<libc::intptr_t, cdataBlockSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2IgnorableWhitespace
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = ::core::mem::transmute::<
        libc::intptr_t,
        processingInstructionSAXFunc,
    >(NULL as libc::intptr_t);
    (*hdlr).comment =
        Some(xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*hdlr).warning = Some(
        xmlParserWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as warningSAXFunc;
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    (*hdlr).initialized = 1 as std::ffi::c_uint;
}
