use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:13"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:13"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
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
    use super::__stddef_size_t_h::size_t;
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
    use super::tree_h::{xmlBufPtr, xmlParserInputBuffer, xmlParserInputBufferPtr};
    extern "C" {
        #[c2rust::src_loc = "189:11"]
        pub fn xmlParserInputBufferRead(
            in_0: xmlParserInputBufferPtr,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "199:11"]
        pub fn xmlFreeParserInputBuffer(in_0: xmlParserInputBufferPtr);
        #[c2rust::src_loc = "201:11"]
        pub fn xmlParserGetDirectory(filename: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    #[c2rust::src_loc = "140:9"]
    pub const XML_XML_NAMESPACE: [std::ffi::c_char; 37] = unsafe {
        *::core::mem::transmute::<&[u8; 37], &[std::ffi::c_char; 37]>(
            b"http://www.w3.org/XML/1998/namespace\0",
        )
    };
    use super::__stddef_size_t_h::size_t;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "120:11"]
        pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar;
        #[c2rust::src_loc = "123:11"]
        pub fn xmlBufShrink(buf: xmlBufPtr, len: size_t) -> size_t;
        #[c2rust::src_loc = "751:11"]
        pub fn xmlCreateIntSubset(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "852:11"]
        pub fn xmlNewText(content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "865:11"]
        pub fn xmlNewTextLen(content: *const xmlChar, len: std::ffi::c_int) -> xmlNodePtr;
        #[c2rust::src_loc = "883:11"]
        pub fn xmlCopyNode(node: xmlNodePtr, recursive: std::ffi::c_int) -> xmlNodePtr;
        #[c2rust::src_loc = "886:11"]
        pub fn xmlDocCopyNode(
            node: xmlNodePtr,
            doc: xmlDocPtr,
            recursive: std::ffi::c_int,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "890:11"]
        pub fn xmlDocCopyNodeList(doc: xmlDocPtr, node: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "893:11"]
        pub fn xmlCopyNodeList(node: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "941:11"]
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "954:11"]
        pub fn xmlAddPrevSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "961:11"]
        pub fn xmlAddNextSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "1028:11"]
        pub fn xmlGetProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "1038:11"]
        pub fn xmlGetNsProp(
            node: *const xmlNode,
            name: *const xmlChar,
            nameSpace: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1071:11"]
        pub fn xmlNodeAddContentLen(cur: xmlNodePtr, content: *const xmlChar, len: std::ffi::c_int);
        #[c2rust::src_loc = "1097:11"]
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1101:11"]
        pub fn xmlNodeSetBase(cur: xmlNodePtr, uri: *const xmlChar);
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
        #[c2rust::src_loc = "177:11"]
        pub fn xmlGetCharEncodingHandler(enc: xmlCharEncoding) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "198:11"]
        pub fn xmlParseCharEncoding(name: *const std::ffi::c_char) -> xmlCharEncoding;
        #[c2rust::src_loc = "223:11"]
        pub fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> std::ffi::c_int;
    }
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
    #[c2rust::src_loc = "139:9"]
    pub const XML_DETECT_IDS: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInputBufferPtr, xmlParserInputPtr,
        xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "822:11"]
        pub fn xmlInitParser();
        #[c2rust::src_loc = "876:11"]
        pub fn xmlParseDocument(ctxt: xmlParserCtxtPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "976:11"]
        pub fn xmlNewParserCtxt() -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "982:11"]
        pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "1069:11"]
        pub fn xmlLoadExternalEntity(
            URL: *const std::ffi::c_char,
            ID: *const std::ffi::c_char,
            ctxt: xmlParserCtxtPtr,
        ) -> xmlParserInputPtr;
        #[c2rust::src_loc = "1125:11"]
        pub fn xmlCtxtUseOptions(
            ctxt: xmlParserCtxtPtr,
            options: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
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
        #[c2rust::src_loc = "44:11"]
        pub fn xmlDictReference(dict: xmlDictPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlDictFree(dict: xmlDictPtr);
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:16"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "88:1"]
    pub type xmlHashScanner = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *const xmlChar) -> (),
    >;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "211:11"]
        pub fn xmlHashScan(table: xmlHashTablePtr, f: xmlHashScanner, data: *mut std::ffi::c_void);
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
    use super::tree_h::{
        _xmlDoc, _xmlDtd, _xmlNode, xmlDoc, xmlDocPtr, xmlElementType, xmlEntityPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "89:11"]
        pub fn xmlAddDocEntity(
            doc: xmlDocPtr,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlEntityPtr;
        #[c2rust::src_loc = "105:11"]
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:19"]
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
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlBuildRelativeURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "68:11"]
        pub fn xmlSaveUri(uri: xmlURIPtr) -> *mut xmlChar;
        #[c2rust::src_loc = "82:11"]
        pub fn xmlURIEscape(str: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:20"]
pub mod xpath_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "290:8"]
    pub struct _xmlXPathContext {
        pub doc: xmlDocPtr,
        pub node: xmlNodePtr,
        pub nb_variables_unused: std::ffi::c_int,
        pub max_variables_unused: std::ffi::c_int,
        pub varHash: xmlHashTablePtr,
        pub nb_types: std::ffi::c_int,
        pub max_types: std::ffi::c_int,
        pub types: xmlXPathTypePtr,
        pub nb_funcs_unused: std::ffi::c_int,
        pub max_funcs_unused: std::ffi::c_int,
        pub funcHash: xmlHashTablePtr,
        pub nb_axis: std::ffi::c_int,
        pub max_axis: std::ffi::c_int,
        pub axis: xmlXPathAxisPtr,
        pub namespaces: *mut xmlNsPtr,
        pub nsNr: std::ffi::c_int,
        pub user: *mut std::ffi::c_void,
        pub contextSize: std::ffi::c_int,
        pub proximityPosition: std::ffi::c_int,
        pub xptr: std::ffi::c_int,
        pub here: xmlNodePtr,
        pub origin: xmlNodePtr,
        pub nsHash: xmlHashTablePtr,
        pub varLookupFunc: xmlXPathVariableLookupFunc,
        pub varLookupData: *mut std::ffi::c_void,
        pub extra: *mut std::ffi::c_void,
        pub function: *const xmlChar,
        pub functionURI: *const xmlChar,
        pub funcLookupFunc: xmlXPathFuncLookupFunc,
        pub funcLookupData: *mut std::ffi::c_void,
        pub tmpNsList: *mut xmlNsPtr,
        pub tmpNsNr: std::ffi::c_int,
        pub userData: *mut std::ffi::c_void,
        pub error: xmlStructuredErrorFunc,
        pub lastError: xmlError,
        pub debugNode: xmlNodePtr,
        pub dict: xmlDictPtr,
        pub flags: std::ffi::c_int,
        pub cache: *mut std::ffi::c_void,
        pub opLimit: std::ffi::c_ulong,
        pub opCount: std::ffi::c_ulong,
        pub depth: std::ffi::c_int,
        pub maxDepth: std::ffi::c_int,
        pub maxParserDepth: std::ffi::c_int,
    }
    #[c2rust::src_loc = "252:1"]
    pub type xmlXPathFuncLookupFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlXPathFunction,
    >;
    #[c2rust::src_loc = "220:1"]
    pub type xmlXPathFunction =
        Option<unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlXPathParserContextPtr = *mut xmlXPathParserContext;
    #[c2rust::src_loc = "41:1"]
    pub type xmlXPathParserContext = _xmlXPathParserContext;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "379:8"]
    pub struct _xmlXPathParserContext {
        pub cur: *const xmlChar,
        pub base: *const xmlChar,
        pub error: std::ffi::c_int,
        pub context: xmlXPathContextPtr,
        pub value: xmlXPathObjectPtr,
        pub valueNr: std::ffi::c_int,
        pub valueMax: std::ffi::c_int,
        pub valueTab: *mut xmlXPathObjectPtr,
        pub comp: xmlXPathCompExprPtr,
        pub xptr: std::ffi::c_int,
        pub ancestor: xmlNodePtr,
        pub valueFrame: std::ffi::c_int,
    }
    #[c2rust::src_loc = "371:1"]
    pub type xmlXPathCompExprPtr = *mut xmlXPathCompExpr;
    #[c2rust::src_loc = "370:1"]
    pub type xmlXPathCompExpr = _xmlXPathCompExpr;
    #[c2rust::src_loc = "115:1"]
    pub type xmlXPathObjectPtr = *mut xmlXPathObject;
    #[c2rust::src_loc = "114:1"]
    pub type xmlXPathObject = _xmlXPathObject;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "116:8"]
    pub struct _xmlXPathObject {
        pub type_0: xmlXPathObjectType,
        pub nodesetval: xmlNodeSetPtr,
        pub boolval: std::ffi::c_int,
        pub floatval: std::ffi::c_double,
        pub stringval: *mut xmlChar,
        pub user: *mut std::ffi::c_void,
        pub index: std::ffi::c_int,
        pub user2: *mut std::ffi::c_void,
        pub index2: std::ffi::c_int,
    }
    #[c2rust::src_loc = "82:1"]
    pub type xmlNodeSetPtr = *mut xmlNodeSet;
    #[c2rust::src_loc = "81:1"]
    pub type xmlNodeSet = _xmlNodeSet;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "83:8"]
    pub struct _xmlNodeSet {
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
    }
    #[c2rust::src_loc = "101:9"]
    pub type xmlXPathObjectType = std::ffi::c_uint;
    #[c2rust::src_loc = "111:5"]
    pub const XPATH_XSLT_TREE: xmlXPathObjectType = 9;
    #[c2rust::src_loc = "110:5"]
    pub const XPATH_USERS: xmlXPathObjectType = 8;
    #[c2rust::src_loc = "109:5"]
    pub const XPATH_LOCATIONSET: xmlXPathObjectType = 7;
    #[c2rust::src_loc = "108:5"]
    pub const XPATH_RANGE: xmlXPathObjectType = 6;
    #[c2rust::src_loc = "107:5"]
    pub const XPATH_POINT: xmlXPathObjectType = 5;
    #[c2rust::src_loc = "106:5"]
    pub const XPATH_STRING: xmlXPathObjectType = 4;
    #[c2rust::src_loc = "105:5"]
    pub const XPATH_NUMBER: xmlXPathObjectType = 3;
    #[c2rust::src_loc = "104:5"]
    pub const XPATH_BOOLEAN: xmlXPathObjectType = 2;
    #[c2rust::src_loc = "103:5"]
    pub const XPATH_NODESET: xmlXPathObjectType = 1;
    #[c2rust::src_loc = "102:5"]
    pub const XPATH_UNDEFINED: xmlXPathObjectType = 0;
    #[c2rust::src_loc = "40:1"]
    pub type xmlXPathContextPtr = *mut xmlXPathContext;
    #[c2rust::src_loc = "39:1"]
    pub type xmlXPathContext = _xmlXPathContext;
    #[c2rust::src_loc = "237:1"]
    pub type xmlXPathVariableLookupFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlXPathObjectPtr,
    >;
    #[c2rust::src_loc = "204:1"]
    pub type xmlXPathAxisPtr = *mut xmlXPathAxis;
    #[c2rust::src_loc = "203:1"]
    pub type xmlXPathAxis = _xmlXPathAxis;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "205:8"]
    pub struct _xmlXPathAxis {
        pub name: *const xmlChar,
        pub func: xmlXPathAxisFunc,
    }
    #[c2rust::src_loc = "196:1"]
    pub type xmlXPathAxisFunc = Option<
        unsafe extern "C" fn(xmlXPathParserContextPtr, xmlXPathObjectPtr) -> xmlXPathObjectPtr,
    >;
    #[c2rust::src_loc = "145:1"]
    pub type xmlXPathTypePtr = *mut xmlXPathType;
    #[c2rust::src_loc = "144:1"]
    pub type xmlXPathType = _xmlXPathType;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "146:8"]
    pub struct _xmlXPathType {
        pub name: *const xmlChar,
        pub func: xmlXPathConvertFunc,
    }
    #[c2rust::src_loc = "138:1"]
    pub type xmlXPathConvertFunc =
        Option<unsafe extern "C" fn(xmlXPathObjectPtr, std::ffi::c_int) -> std::ffi::c_int>;
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{xmlDocPtr, xmlNodePtr, xmlNsPtr};
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "370:16"]
        pub type _xmlXPathCompExpr;
        #[c2rust::src_loc = "449:11"]
        pub fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
        #[c2rust::src_loc = "508:11"]
        pub fn xmlXPathFreeContext(ctxt: xmlXPathContextPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpointer.h:21"]
pub mod xpointer_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "36:8"]
    pub struct _xmlLocationSet {
        pub locNr: std::ffi::c_int,
        pub locMax: std::ffi::c_int,
        pub locTab: *mut xmlXPathObjectPtr,
    }
    #[c2rust::src_loc = "34:1"]
    pub type xmlLocationSet = _xmlLocationSet;
    #[c2rust::src_loc = "35:1"]
    pub type xmlLocationSetPtr = *mut xmlLocationSet;
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    use super::xpath_h::{xmlXPathContext, xmlXPathContextPtr, xmlXPathObjectPtr};
    extern "C" {
        #[c2rust::src_loc = "95:11"]
        pub fn xmlXPtrNewContext(
            doc: xmlDocPtr,
            here: xmlNodePtr,
            origin: xmlNodePtr,
        ) -> xmlXPathContextPtr;
        #[c2rust::src_loc = "99:11"]
        pub fn xmlXPtrEval(str: *const xmlChar, ctx: xmlXPathContextPtr) -> xmlXPathObjectPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xinclude.h:28"]
pub mod xinclude_h {
    #[c2rust::src_loc = "86:1"]
    pub type xmlXIncludeCtxt = _xmlXIncludeCtxt;
    #[c2rust::src_loc = "87:1"]
    pub type xmlXIncludeCtxtPtr = *mut xmlXIncludeCtxt;
    #[c2rust::src_loc = "30:9"]
    pub const XINCLUDE_NS: [std::ffi::c_char; 32] = unsafe {
        *::core::mem::transmute::<&[u8; 32], &[std::ffi::c_char; 32]>(
            b"http://www.w3.org/2003/XInclude\0",
        )
    };
    #[c2rust::src_loc = "36:9"]
    pub const XINCLUDE_OLD_NS: [std::ffi::c_char; 32] = unsafe {
        *::core::mem::transmute::<&[u8; 32], &[std::ffi::c_char; 32]>(
            b"http://www.w3.org/2001/XInclude\0",
        )
    };
    #[c2rust::src_loc = "42:9"]
    pub const XINCLUDE_NODE: [std::ffi::c_char; 8] =
        unsafe { *::core::mem::transmute::<&[u8; 8], &[std::ffi::c_char; 8]>(b"include\0") };
    #[c2rust::src_loc = "48:9"]
    pub const XINCLUDE_FALLBACK: [std::ffi::c_char; 9] =
        unsafe { *::core::mem::transmute::<&[u8; 9], &[std::ffi::c_char; 9]>(b"fallback\0") };
    #[c2rust::src_loc = "54:9"]
    pub const XINCLUDE_HREF: [std::ffi::c_char; 5] =
        unsafe { *::core::mem::transmute::<&[u8; 5], &[std::ffi::c_char; 5]>(b"href\0") };
    #[c2rust::src_loc = "60:9"]
    pub const XINCLUDE_PARSE: [std::ffi::c_char; 6] =
        unsafe { *::core::mem::transmute::<&[u8; 6], &[std::ffi::c_char; 6]>(b"parse\0") };
    #[c2rust::src_loc = "66:9"]
    pub const XINCLUDE_PARSE_XML: [std::ffi::c_char; 4] =
        unsafe { *::core::mem::transmute::<&[u8; 4], &[std::ffi::c_char; 4]>(b"xml\0") };
    #[c2rust::src_loc = "72:9"]
    pub const XINCLUDE_PARSE_TEXT: [std::ffi::c_char; 5] =
        unsafe { *::core::mem::transmute::<&[u8; 5], &[std::ffi::c_char; 5]>(b"text\0") };
    #[c2rust::src_loc = "78:9"]
    pub const XINCLUDE_PARSE_ENCODING: [std::ffi::c_char; 9] =
        unsafe { *::core::mem::transmute::<&[u8; 9], &[std::ffi::c_char; 9]>(b"encoding\0") };
    #[c2rust::src_loc = "84:9"]
    pub const XINCLUDE_PARSE_XPOINTER: [std::ffi::c_char; 9] =
        unsafe { *::core::mem::transmute::<&[u8; 9], &[std::ffi::c_char; 9]>(b"xpointer\0") };
    use super::_xmlXIncludeCtxt;
}
#[c2rust::header_src = "/usr/include/string.h:15"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:22"]
pub mod parserInternals_h {
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "371:11"]
        pub fn xmlFreeInputStream(input: xmlParserInputPtr);
        #[c2rust::src_loc = "543:11"]
        pub fn inputPush(ctxt: xmlParserCtxtPtr, value: xmlParserInputPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "554:11"]
        pub fn xmlStringCurrentChar(
            ctxt: xmlParserCtxtPtr,
            cur: *const xmlChar,
            len: *mut std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:30"]
pub mod buf_h {
    use super::__stddef_size_t_h::size_t;
    use super::tree_h::{xmlBuf, xmlBufPtr};
    extern "C" {
        #[c2rust::src_loc = "47:1"]
        pub fn xmlBufLength(buf: xmlBufPtr) -> size_t;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:16"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
use self::buf_h::xmlBufLength;
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictFree, xmlDictPtr, xmlDictReference};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncCloseFunc, xmlCharEncoding, xmlCharEncodingHandler,
    xmlCharEncodingHandlerPtr, xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
    xmlGetCharEncodingHandler, xmlParseCharEncoding, XML_CHAR_ENCODING_2022_JP,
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
    _xmlEntity, xmlAddDocEntity, xmlEntityType, xmlGetDocEntity,
    XML_EXTERNAL_GENERAL_PARSED_ENTITY, XML_EXTERNAL_GENERAL_UNPARSED_ENTITY,
    XML_EXTERNAL_PARAMETER_ENTITY, XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{xmlFree, xmlMalloc, xmlRealloc};
pub use self::hash_h::{_xmlHashTable, xmlHashScan, xmlHashScanner, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
use self::parserInternals_h::{inputPush, xmlFreeInputStream, xmlStringCurrentChar};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlCtxtUseOptions, xmlFreeParserCtxt, xmlInitParser,
    xmlLoadExternalEntity, xmlNewParserCtxt, xmlParseDocument, xmlParserInputDeallocate,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, C2RustUnnamed_1,
    XML_DETECT_IDS, XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT,
    XML_PARSER_CONTENT, XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL,
    XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC,
    XML_PARSER_PI, XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START,
    XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL, XML_PARSE_BIG_LINES, XML_PARSE_COMPACT,
    XML_PARSE_DOM, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD, XML_PARSE_DTDVALID, XML_PARSE_HUGE,
    XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX, XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA,
    XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR, XML_PARSE_NONET, XML_PARSE_NOWARNING,
    XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10, XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC,
    XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_RECOVER, XML_PARSE_SAX,
    XML_PARSE_SAX1, XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE,
};
use self::string_h::memset;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAddChild, xmlAddNextSibling, xmlAddPrevSibling, xmlAttr, xmlAttrPtr, xmlAttributeType,
    xmlBuf, xmlBufContent, xmlBufPtr, xmlBufShrink, xmlCopyNode, xmlCopyNodeList,
    xmlCreateIntSubset, xmlDoc, xmlDocCopyNode, xmlDocCopyNodeList, xmlDocGetRootElement,
    xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent, xmlElementContentOccur, xmlElementContentPtr,
    xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr, xmlEnumeration,
    xmlEnumerationPtr, xmlFreeDoc, xmlFreeNode, xmlGetNsProp, xmlGetProp, xmlNewDocNode,
    xmlNewText, xmlNewTextLen, xmlNode, xmlNodeAddContentLen, xmlNodeGetBase, xmlNodePtr,
    xmlNodeSetBase, xmlNs, xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput,
    xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocator,
    xmlSAXLocatorPtr, xmlUnlinkNode, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS,
    XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START, XML_XML_NAMESPACE,
};
pub use self::uri_h::{
    _xmlURI, xmlBuildRelativeURI, xmlBuildURI, xmlFreeURI, xmlParseURI, xmlSaveUri, xmlURI,
    xmlURIEscape, xmlURIPtr,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidState, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xinclude_h::{
    xmlXIncludeCtxt, xmlXIncludeCtxtPtr, XINCLUDE_FALLBACK, XINCLUDE_HREF, XINCLUDE_NODE,
    XINCLUDE_NS, XINCLUDE_OLD_NS, XINCLUDE_PARSE, XINCLUDE_PARSE_ENCODING, XINCLUDE_PARSE_TEXT,
    XINCLUDE_PARSE_XML, XINCLUDE_PARSE_XPOINTER,
};
pub use self::xmlIO_h::{
    _xmlParserInputBuffer, xmlFreeParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback,
    xmlParserGetDirectory, xmlParserInputBufferRead,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrchr, xmlStrdup};
pub use self::xpath_h::{
    _xmlNodeSet, _xmlXPathAxis, _xmlXPathCompExpr, _xmlXPathContext, _xmlXPathObject,
    _xmlXPathParserContext, _xmlXPathType, xmlNodeSet, xmlNodeSetPtr, xmlXPathAxis,
    xmlXPathAxisFunc, xmlXPathAxisPtr, xmlXPathCompExpr, xmlXPathCompExprPtr, xmlXPathContext,
    xmlXPathContextPtr, xmlXPathConvertFunc, xmlXPathFreeContext, xmlXPathFreeObject,
    xmlXPathFuncLookupFunc, xmlXPathFunction, xmlXPathObject, xmlXPathObjectPtr,
    xmlXPathObjectType, xmlXPathParserContext, xmlXPathParserContextPtr, xmlXPathType,
    xmlXPathTypePtr, xmlXPathVariableLookupFunc, XPATH_BOOLEAN, XPATH_LOCATIONSET, XPATH_NODESET,
    XPATH_NUMBER, XPATH_POINT, XPATH_RANGE, XPATH_STRING, XPATH_UNDEFINED, XPATH_USERS,
    XPATH_XSLT_TREE,
};
pub use self::xpointer_h::{
    _xmlLocationSet, xmlLocationSet, xmlLocationSetPtr, xmlXPtrEval, xmlXPtrNewContext,
};
extern "C" {
    #[c2rust::src_loc = "896:1"]
    pub fn xmlXPtrAdvanceNode(cur: xmlNodePtr, level: *mut std::ffi::c_int) -> xmlNodePtr;
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "66:8"]
pub struct _xmlXIncludeCtxt {
    pub doc: xmlDocPtr,
    pub incBase: std::ffi::c_int,
    pub incNr: std::ffi::c_int,
    pub incMax: std::ffi::c_int,
    pub incTab: *mut xmlXIncludeRefPtr,
    pub txtNr: std::ffi::c_int,
    pub txtMax: std::ffi::c_int,
    pub txtTab: *mut xmlNodePtr,
    pub txturlTab: *mut xmlURL,
    pub url: *mut xmlChar,
    pub urlNr: std::ffi::c_int,
    pub urlMax: std::ffi::c_int,
    pub urlTab: *mut *mut xmlChar,
    pub nbErrors: std::ffi::c_int,
    pub legacy: std::ffi::c_int,
    pub parseFlags: std::ffi::c_int,
    pub base: *mut xmlChar,
    pub _private: *mut std::ffi::c_void,
}
#[c2rust::src_loc = "50:1"]
pub type xmlURL = *mut xmlChar;
#[c2rust::src_loc = "53:1"]
pub type xmlXIncludeRefPtr = *mut xmlXIncludeRef;
#[c2rust::src_loc = "52:1"]
pub type xmlXIncludeRef = _xmlXIncludeRef;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "54:8"]
pub struct _xmlXIncludeRef {
    pub URI: *mut xmlChar,
    pub fragment: *mut xmlChar,
    pub doc: xmlDocPtr,
    pub ref_0: xmlNodePtr,
    pub inc: xmlNodePtr,
    pub xml: std::ffi::c_int,
    pub count: std::ffi::c_int,
    pub xptr: xmlXPathObjectPtr,
    pub emptyFb: std::ffi::c_int,
}
#[c2rust::src_loc = "1248:1"]
pub type xmlXIncludeMergeData = _xmlXIncludeMergeData;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1250:8"]
pub struct _xmlXIncludeMergeData {
    pub doc: xmlDocPtr,
    pub ctxt: xmlXIncludeCtxtPtr,
}
#[c2rust::src_loc = "1249:1"]
pub type xmlXIncludeMergeDataPtr = *mut xmlXIncludeMergeData;
#[c2rust::src_loc = "32:9"]
pub const XINCLUDE_MAX_DEPTH: std::ffi::c_int = unsafe { 40 as std::ffi::c_int };
#[c2rust::src_loc = "107:1"]
unsafe extern "C" fn xmlXIncludeErrMemory(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut node: xmlNodePtr,
    mut extra: *const std::ffi::c_char,
) {
    if !ctxt.is_null() {
        (*ctxt).nbErrors += 1;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_XINCLUDE as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        extra,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
        extra,
    );
}
#[c2rust::src_loc = "128:1"]
unsafe extern "C" fn xmlXIncludeErr(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut node: xmlNodePtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut extra: *const xmlChar,
) {
    if !ctxt.is_null() {
        (*ctxt).nbErrors += 1;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_XINCLUDE as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        extra as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        extra as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "171:1"]
unsafe extern "C" fn xmlXIncludeGetProp(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut cur: xmlNodePtr,
    mut name: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    ret = xmlGetNsProp(
        cur as *const xmlNode,
        XINCLUDE_NS.as_ptr() as *const xmlChar,
        name,
    );
    if !ret.is_null() {
        return ret;
    }
    if (*ctxt).legacy != 0 as std::ffi::c_int {
        ret = xmlGetNsProp(
            cur as *const xmlNode,
            XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
            name,
        );
        if !ret.is_null() {
            return ret;
        }
    }
    ret = xmlGetProp(cur as *const xmlNode, name);
    return ret;
}
#[c2rust::src_loc = "193:1"]
unsafe extern "C" fn xmlXIncludeFreeRef(mut ref_0: xmlXIncludeRefPtr) {
    if ref_0.is_null() {
        return;
    }
    if !((*ref_0).doc).is_null() {
        xmlFreeDoc((*ref_0).doc);
    }
    if !((*ref_0).URI).is_null() {
        xmlFree.expect("non-null function pointer")((*ref_0).URI as *mut std::ffi::c_void);
    }
    if !((*ref_0).fragment).is_null() {
        xmlFree.expect("non-null function pointer")((*ref_0).fragment as *mut std::ffi::c_void);
    }
    if !((*ref_0).xptr).is_null() {
        xmlXPathFreeObject((*ref_0).xptr);
    }
    xmlFree.expect("non-null function pointer")(ref_0 as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "224:1"]
unsafe extern "C" fn xmlXIncludeNewRef(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut URI: *const xmlChar,
    mut ref_0: xmlNodePtr,
) -> xmlXIncludeRefPtr {
    let mut ret: xmlXIncludeRefPtr = 0 as *mut xmlXIncludeRef;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXIncludeRef>() as size_t
    ) as xmlXIncludeRefPtr;
    if ret.is_null() {
        xmlXIncludeErrMemory(
            ctxt,
            ref_0,
            b"growing XInclude context\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXIncludeRefPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXIncludeRef>() as size_t,
    );
    if URI.is_null() {
        (*ret).URI = NULL as *mut xmlChar;
    } else {
        (*ret).URI = xmlStrdup(URI);
    }
    (*ret).fragment = NULL as *mut xmlChar;
    (*ret).ref_0 = ref_0;
    (*ret).doc = NULL as xmlDocPtr;
    (*ret).count = 0 as std::ffi::c_int;
    (*ret).xml = 0 as std::ffi::c_int;
    (*ret).inc = NULL as xmlNodePtr;
    if (*ctxt).incMax == 0 as std::ffi::c_int {
        (*ctxt).incMax = 4 as std::ffi::c_int;
        (*ctxt).incTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).incMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlXIncludeRefPtr>() as size_t),
        ) as *mut xmlXIncludeRefPtr;
        if ((*ctxt).incTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                ref_0,
                b"growing XInclude context\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlXIncludeFreeRef(ret);
            return 0 as xmlXIncludeRefPtr;
        }
    }
    if (*ctxt).incNr >= (*ctxt).incMax {
        (*ctxt).incMax *= 2 as std::ffi::c_int;
        (*ctxt).incTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).incTab as *mut std::ffi::c_void,
            ((*ctxt).incMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlXIncludeRefPtr>() as size_t),
        ) as *mut xmlXIncludeRefPtr;
        if ((*ctxt).incTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                ref_0,
                b"growing XInclude context\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlXIncludeFreeRef(ret);
            return 0 as xmlXIncludeRefPtr;
        }
    }
    let fresh0 = (*ctxt).incNr;
    (*ctxt).incNr = (*ctxt).incNr + 1;
    let ref mut fresh1 = *((*ctxt).incTab).offset(fresh0 as isize);
    *fresh1 = ret;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "280:1"]
pub unsafe extern "C" fn xmlXIncludeNewContext(mut doc: xmlDocPtr) -> xmlXIncludeCtxtPtr {
    let mut ret: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    if doc.is_null() {
        return 0 as xmlXIncludeCtxtPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXIncludeCtxt>() as size_t
    ) as xmlXIncludeCtxtPtr;
    if ret.is_null() {
        xmlXIncludeErrMemory(
            NULL as xmlXIncludeCtxtPtr,
            doc as xmlNodePtr,
            b"creating XInclude context\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXIncludeCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXIncludeCtxt>() as size_t,
    );
    (*ret).doc = doc;
    (*ret).incNr = 0 as std::ffi::c_int;
    (*ret).incBase = 0 as std::ffi::c_int;
    (*ret).incMax = 0 as std::ffi::c_int;
    (*ret).incTab = NULL as *mut xmlXIncludeRefPtr;
    (*ret).nbErrors = 0 as std::ffi::c_int;
    return ret;
}
#[c2rust::src_loc = "314:1"]
unsafe extern "C" fn xmlXIncludeURLPush(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    if (*ctxt).urlNr > XINCLUDE_MAX_DEPTH {
        xmlXIncludeErr(
            ctxt,
            NULL as xmlNodePtr,
            XML_XINCLUDE_RECURSION as std::ffi::c_int,
            b"detected a recursion in %s\n\0" as *const u8 as *const std::ffi::c_char,
            value,
        );
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).urlTab).is_null() {
        (*ctxt).urlMax = 4 as std::ffi::c_int;
        (*ctxt).urlNr = 0 as std::ffi::c_int;
        (*ctxt).urlTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).urlMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
        ) as *mut *mut xmlChar;
        if ((*ctxt).urlTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"adding URL\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if (*ctxt).urlNr >= (*ctxt).urlMax {
        (*ctxt).urlMax *= 2 as std::ffi::c_int;
        (*ctxt).urlTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).urlTab as *mut std::ffi::c_void,
            ((*ctxt).urlMax as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
        ) as *mut *mut xmlChar;
        if ((*ctxt).urlTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"adding URL\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    let ref mut fresh2 = *((*ctxt).urlTab).offset((*ctxt).urlNr as isize);
    *fresh2 = xmlStrdup(value);
    (*ctxt).url = *fresh2;
    let fresh3 = (*ctxt).urlNr;
    (*ctxt).urlNr = (*ctxt).urlNr + 1;
    return fresh3;
}
#[c2rust::src_loc = "354:1"]
unsafe extern "C" fn xmlXIncludeURLPop(mut ctxt: xmlXIncludeCtxtPtr) {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if (*ctxt).urlNr <= 0 as std::ffi::c_int {
        return;
    }
    (*ctxt).urlNr -= 1;
    if (*ctxt).urlNr > 0 as std::ffi::c_int {
        (*ctxt).url = *((*ctxt).urlTab).offset(((*ctxt).urlNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).url = NULL as *mut xmlChar;
    }
    ret = *((*ctxt).urlTab).offset((*ctxt).urlNr as isize);
    let ref mut fresh4 = *((*ctxt).urlTab).offset((*ctxt).urlNr as isize);
    *fresh4 = NULL as *mut xmlChar;
    if !ret.is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "378:1"]
pub unsafe extern "C" fn xmlXIncludeFreeContext(mut ctxt: xmlXIncludeCtxtPtr) {
    let mut i: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    while (*ctxt).urlNr > 0 as std::ffi::c_int {
        xmlXIncludeURLPop(ctxt);
    }
    if !((*ctxt).urlTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).urlTab as *mut std::ffi::c_void);
    }
    i = 0 as std::ffi::c_int;
    while i < (*ctxt).incNr {
        if !(*((*ctxt).incTab).offset(i as isize)).is_null() {
            xmlXIncludeFreeRef(*((*ctxt).incTab).offset(i as isize));
        }
        i += 1;
    }
    if !((*ctxt).txturlTab).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).txtNr {
            if !(*((*ctxt).txturlTab).offset(i as isize)).is_null() {
                xmlFree.expect("non-null function pointer")(
                    *((*ctxt).txturlTab).offset(i as isize) as *mut std::ffi::c_void,
                );
            }
            i += 1;
        }
    }
    if !((*ctxt).incTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).incTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).txtTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).txtTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).txturlTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).txturlTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).base).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).base as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "420:1"]
unsafe extern "C" fn xmlXIncludeParseFile(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut URL: *const std::ffi::c_char,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut pctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    xmlInitParser();
    pctxt = xmlNewParserCtxt();
    if pctxt.is_null() {
        xmlXIncludeErrMemory(
            ctxt,
            NULL as xmlNodePtr,
            b"cannot allocate parser context\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlDocPtr;
    }
    (*pctxt)._private = (*ctxt)._private;
    if !((*ctxt).doc).is_null() && !((*(*ctxt).doc).dict).is_null() {
        if !((*pctxt).dict).is_null() {
            xmlDictFree((*pctxt).dict);
        }
        (*pctxt).dict = (*(*ctxt).doc).dict as xmlDictPtr;
        xmlDictReference((*pctxt).dict);
    }
    xmlCtxtUseOptions(
        pctxt,
        (*ctxt).parseFlags | XML_PARSE_DTDLOAD as std::ffi::c_int,
    );
    inputStream = xmlLoadExternalEntity(URL, NULL as *const std::ffi::c_char, pctxt);
    if inputStream.is_null() {
        xmlFreeParserCtxt(pctxt);
        return 0 as xmlDocPtr;
    }
    inputPush(pctxt, inputStream);
    if ((*pctxt).directory).is_null() {
        (*pctxt).directory = xmlParserGetDirectory(URL);
    }
    (*pctxt).loadsubset |= XML_DETECT_IDS;
    xmlParseDocument(pctxt);
    if (*pctxt).wellFormed != 0 {
        ret = (*pctxt).myDoc;
    } else {
        ret = NULL as xmlDocPtr;
        if !((*pctxt).myDoc).is_null() {
            xmlFreeDoc((*pctxt).myDoc);
        }
        (*pctxt).myDoc = NULL as xmlDocPtr;
    }
    xmlFreeParserCtxt(pctxt);
    return ret;
}
#[c2rust::src_loc = "488:1"]
unsafe extern "C" fn xmlXIncludeAddNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut cur: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ref_0: xmlXIncludeRefPtr = 0 as *mut xmlXIncludeRef;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut fragment: *mut xmlChar = NULL as *mut xmlChar;
    let mut href: *mut xmlChar = 0 as *mut xmlChar;
    let mut parse: *mut xmlChar = 0 as *mut xmlChar;
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    let mut xml: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut local: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    href = xmlXIncludeGetProp(ctxt, cur, XINCLUDE_HREF.as_ptr() as *const xmlChar);
    if href.is_null() {
        href = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        if href.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    if *href.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
        || *href.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
    {
        local = 1 as std::ffi::c_int;
    }
    parse = xmlXIncludeGetProp(ctxt, cur, XINCLUDE_PARSE.as_ptr() as *const xmlChar);
    if !parse.is_null() {
        if xmlStrEqual(parse, XINCLUDE_PARSE_XML.as_ptr() as *const xmlChar) != 0 {
            xml = 1 as std::ffi::c_int;
        } else if xmlStrEqual(parse, XINCLUDE_PARSE_TEXT.as_ptr() as *const xmlChar) != 0 {
            xml = 0 as std::ffi::c_int;
        } else {
            xmlXIncludeErr(
                ctxt,
                cur,
                XML_XINCLUDE_PARSE_VALUE as std::ffi::c_int,
                b"invalid value %s for 'parse'\n\0" as *const u8 as *const std::ffi::c_char,
                parse,
            );
            if !href.is_null() {
                xmlFree.expect("non-null function pointer")(href as *mut std::ffi::c_void);
            }
            if !parse.is_null() {
                xmlFree.expect("non-null function pointer")(parse as *mut std::ffi::c_void);
            }
            return -(1 as std::ffi::c_int);
        }
    }
    base = xmlNodeGetBase((*ctxt).doc as *const xmlDoc, cur as *const xmlNode);
    if base.is_null() {
        URI = xmlBuildURI(href, (*(*ctxt).doc).URL);
    } else {
        URI = xmlBuildURI(href, base);
    }
    if URI.is_null() {
        let mut escbase: *mut xmlChar = 0 as *mut xmlChar;
        let mut eschref: *mut xmlChar = 0 as *mut xmlChar;
        escbase = xmlURIEscape(base);
        eschref = xmlURIEscape(href);
        URI = xmlBuildURI(eschref, escbase);
        if !escbase.is_null() {
            xmlFree.expect("non-null function pointer")(escbase as *mut std::ffi::c_void);
        }
        if !eschref.is_null() {
            xmlFree.expect("non-null function pointer")(eschref as *mut std::ffi::c_void);
        }
    }
    if !parse.is_null() {
        xmlFree.expect("non-null function pointer")(parse as *mut std::ffi::c_void);
    }
    if !href.is_null() {
        xmlFree.expect("non-null function pointer")(href as *mut std::ffi::c_void);
    }
    if !base.is_null() {
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
    if URI.is_null() {
        xmlXIncludeErr(
            ctxt,
            cur,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"failed build URL\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    fragment = xmlXIncludeGetProp(
        ctxt,
        cur,
        XINCLUDE_PARSE_XPOINTER.as_ptr() as *const xmlChar,
    );
    uri = xmlParseURI(URI as *const std::ffi::c_char);
    if uri.is_null() {
        xmlXIncludeErr(
            ctxt,
            cur,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            URI,
        );
        if !fragment.is_null() {
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
        }
        xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    if !((*uri).fragment).is_null() {
        if (*ctxt).legacy != 0 as std::ffi::c_int {
            if fragment.is_null() {
                fragment = (*uri).fragment as *mut xmlChar;
            } else {
                xmlFree.expect("non-null function pointer")(
                    (*uri).fragment as *mut std::ffi::c_void,
                );
            }
        } else {
            xmlXIncludeErr(
                ctxt,
                cur,
                XML_XINCLUDE_FRAGMENT_ID as std::ffi::c_int,
                b"Invalid fragment identifier in URI %s use the xpointer attribute\n\0" as *const u8
                    as *const std::ffi::c_char,
                URI,
            );
            if !fragment.is_null() {
                xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
            }
            xmlFreeURI(uri);
            xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        (*uri).fragment = NULL as *mut std::ffi::c_char;
    }
    URL = xmlSaveUri(uri);
    xmlFreeURI(uri);
    xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
    if URL.is_null() {
        xmlXIncludeErr(
            ctxt,
            cur,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            URI,
        );
        if !fragment.is_null() {
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
        }
        return -(1 as std::ffi::c_int);
    }
    if local == 1 as std::ffi::c_int
        && xml == 1 as std::ffi::c_int
        && (fragment.is_null()
            || *fragment.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int)
    {
        xmlXIncludeErr(
            ctxt,
            cur,
            XML_XINCLUDE_RECURSION as std::ffi::c_int,
            b"detected a local recursion with no xpointer in %s\n\0" as *const u8
                as *const std::ffi::c_char,
            URL,
        );
        if !fragment.is_null() {
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
        }
        return -(1 as std::ffi::c_int);
    }
    if local == 0 && xml == 1 as std::ffi::c_int {
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).urlNr {
            if xmlStrEqual(URL, *((*ctxt).urlTab).offset(i as isize)) != 0 {
                xmlXIncludeErr(
                    ctxt,
                    cur,
                    XML_XINCLUDE_RECURSION as std::ffi::c_int,
                    b"detected a recursion in %s\n\0" as *const u8 as *const std::ffi::c_char,
                    URL,
                );
                return -(1 as std::ffi::c_int);
            }
            i += 1;
        }
    }
    ref_0 = xmlXIncludeNewRef(ctxt, URL, cur);
    if ref_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ref_0).fragment = fragment;
    (*ref_0).doc = NULL as xmlDocPtr;
    (*ref_0).xml = xml;
    (*ref_0).count = 1 as std::ffi::c_int;
    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "663:1"]
unsafe extern "C" fn xmlXIncludeRecurseDoc(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut doc: xmlDocPtr,
    url: xmlURL,
) {
    let mut newctxt: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    let mut i: std::ffi::c_int = 0;
    newctxt = xmlXIncludeNewContext(doc);
    if !newctxt.is_null() {
        (*newctxt)._private = (*ctxt)._private;
        (*newctxt).incMax = (*ctxt).incMax;
        (*newctxt).incNr = (*ctxt).incNr;
        (*newctxt).incTab = xmlMalloc.expect("non-null function pointer")(
            ((*newctxt).incMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlXIncludeRefPtr>() as size_t),
        ) as *mut xmlXIncludeRefPtr;
        if ((*newctxt).incTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                doc as xmlNodePtr,
                b"processing doc\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(newctxt as *mut std::ffi::c_void);
            return;
        }
        (*newctxt).urlMax = (*ctxt).urlMax;
        (*newctxt).urlNr = (*ctxt).urlNr;
        (*newctxt).urlTab = (*ctxt).urlTab;
        (*newctxt).base = xmlStrdup((*ctxt).base);
        (*newctxt).incBase = (*ctxt).incNr;
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).incNr {
            let ref mut fresh5 = *((*newctxt).incTab).offset(i as isize);
            *fresh5 = *((*ctxt).incTab).offset(i as isize);
            let ref mut fresh6 = (**((*newctxt).incTab).offset(i as isize)).count;
            *fresh6 += 1;
            i += 1;
        }
        (*newctxt).parseFlags = (*ctxt).parseFlags;
        xmlXIncludeDoProcess(newctxt, doc, xmlDocGetRootElement(doc as *const xmlDoc));
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).incNr {
            let ref mut fresh7 = (**((*newctxt).incTab).offset(i as isize)).count;
            *fresh7 -= 1;
            let ref mut fresh8 = *((*newctxt).incTab).offset(i as isize);
            *fresh8 = NULL as xmlXIncludeRefPtr;
            i += 1;
        }
        (*ctxt).urlTab = (*newctxt).urlTab;
        (*ctxt).urlMax = (*newctxt).urlMax;
        (*newctxt).urlMax = 0 as std::ffi::c_int;
        (*newctxt).urlNr = 0 as std::ffi::c_int;
        (*newctxt).urlTab = NULL as *mut *mut xmlChar;
        xmlXIncludeFreeContext(newctxt);
    }
}
#[c2rust::src_loc = "757:1"]
unsafe extern "C" fn xmlXIncludeAddTxt(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut txt: xmlNodePtr,
    url: xmlURL,
) {
    if (*ctxt).txtMax == 0 as std::ffi::c_int {
        (*ctxt).txtMax = 4 as std::ffi::c_int;
        (*ctxt).txtTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).txtMax as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*ctxt).txtTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"processing text\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        (*ctxt).txturlTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).txtMax as size_t).wrapping_mul(::core::mem::size_of::<xmlURL>() as size_t),
        ) as *mut xmlURL;
        if ((*ctxt).txturlTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"processing text\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
    }
    if (*ctxt).txtNr >= (*ctxt).txtMax {
        (*ctxt).txtMax *= 2 as std::ffi::c_int;
        (*ctxt).txtTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).txtTab as *mut std::ffi::c_void,
            ((*ctxt).txtMax as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*ctxt).txtTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"processing text\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        (*ctxt).txturlTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).txturlTab as *mut std::ffi::c_void,
            ((*ctxt).txtMax as size_t).wrapping_mul(::core::mem::size_of::<xmlURL>() as size_t),
        ) as *mut xmlURL;
        if ((*ctxt).txturlTab).is_null() {
            xmlXIncludeErrMemory(
                ctxt,
                NULL as xmlNodePtr,
                b"processing text\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
    }
    let ref mut fresh9 = *((*ctxt).txtTab).offset((*ctxt).txtNr as isize);
    *fresh9 = txt;
    let ref mut fresh10 = *((*ctxt).txturlTab).offset((*ctxt).txtNr as isize);
    *fresh10 = xmlStrdup(url as *const xmlChar) as xmlURL;
    (*ctxt).txtNr += 1;
}
#[c2rust::src_loc = "817:1"]
unsafe extern "C" fn xmlXIncludeCopyNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut target: xmlDocPtr,
    mut source: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> xmlNodePtr {
    let mut result: xmlNodePtr = NULL as xmlNodePtr;
    if ctxt.is_null() || target.is_null() || source.is_null() || elem.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*elem).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        return 0 as xmlNodePtr;
    }
    if (*elem).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        result = xmlXIncludeCopyNodeList(ctxt, target, source, (*elem).children as xmlNodePtr);
    } else {
        result = xmlDocCopyNode(elem, target, 1 as std::ffi::c_int);
    }
    return result;
}
#[c2rust::src_loc = "844:1"]
unsafe extern "C" fn xmlXIncludeCopyNodeList(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut target: xmlDocPtr,
    mut source: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut res: xmlNodePtr = 0 as *mut xmlNode;
    let mut result: xmlNodePtr = NULL as xmlNodePtr;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    if ctxt.is_null() || target.is_null() || source.is_null() || elem.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = elem;
    while !cur.is_null() {
        res = xmlXIncludeCopyNode(ctxt, target, source, cur);
        if !res.is_null() {
            if result.is_null() {
                last = res;
                result = last;
            } else {
                (*last).next = res as *mut _xmlNode;
                (*res).prev = last as *mut _xmlNode;
                last = res;
            }
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return result;
}
#[c2rust::src_loc = "876:1"]
unsafe extern "C" fn xmlXIncludeGetNthChild(
    mut cur: xmlNodePtr,
    mut no: std::ffi::c_int,
) -> xmlNodePtr {
    let mut i: std::ffi::c_int = 0;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    cur = (*cur).children as xmlNodePtr;
    i = 0 as std::ffi::c_int;
    while i <= no {
        if cur.is_null() {
            return cur;
        }
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            i += 1;
            if i == no {
                break;
            }
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return cur;
}
#[c2rust::src_loc = "909:1"]
unsafe extern "C" fn xmlXIncludeCopyRange(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut target: xmlDocPtr,
    mut source: xmlDocPtr,
    mut range: xmlXPathObjectPtr,
) -> xmlNodePtr {
    let mut list: xmlNodePtr = NULL as xmlNodePtr;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    let mut listParent: xmlNodePtr = NULL as xmlNodePtr;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut tmp2: xmlNodePtr = 0 as *mut xmlNode;
    let mut start: xmlNodePtr = 0 as *mut xmlNode;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut end: xmlNodePtr = 0 as *mut xmlNode;
    let mut index1: std::ffi::c_int = 0;
    let mut index2: std::ffi::c_int = 0;
    let mut level: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut lastLevel: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut endLevel: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut endFlag: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || target.is_null() || source.is_null() || range.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*range).type_0 as std::ffi::c_uint != XPATH_RANGE as std::ffi::c_int as std::ffi::c_uint {
        return 0 as xmlNodePtr;
    }
    start = (*range).user as xmlNodePtr;
    if start.is_null()
        || (*start).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    end = (*range).user2 as xmlNodePtr;
    if end.is_null() {
        return xmlDocCopyNode(start, target, 1 as std::ffi::c_int);
    }
    if (*end).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    cur = start;
    index1 = (*range).index;
    index2 = (*range).index2;
    while !cur.is_null() {
        if level < 0 as std::ffi::c_int {
            while level < 0 as std::ffi::c_int {
                tmp2 = xmlDocCopyNode(listParent, target, 2 as std::ffi::c_int);
                xmlAddChild(tmp2, list);
                list = tmp2;
                listParent = (*listParent).parent as xmlNodePtr;
                level += 1;
            }
            last = list;
            lastLevel = 0 as std::ffi::c_int;
        }
        while level < lastLevel {
            last = (*last).parent as xmlNodePtr;
            lastLevel -= 1;
        }
        if cur == end {
            if (*cur).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                let mut content: *const xmlChar = (*cur).content;
                let mut len: std::ffi::c_int = 0;
                if content.is_null() {
                    tmp = xmlNewTextLen(NULL as *const xmlChar, 0 as std::ffi::c_int);
                } else {
                    len = index2;
                    if cur == start && index1 > 1 as std::ffi::c_int {
                        content = content.offset((index1 - 1 as std::ffi::c_int) as isize);
                        len -= index1 - 1 as std::ffi::c_int;
                    } else {
                        len = index2;
                    }
                    tmp = xmlNewTextLen(content, len);
                }
                if list.is_null() {
                    return tmp;
                }
                if level == lastLevel {
                    xmlAddNextSibling(last, tmp);
                } else {
                    xmlAddChild(last, tmp);
                }
                return list;
            } else {
                endLevel = level;
                endFlag = 1 as std::ffi::c_int;
                tmp = xmlDocCopyNode(cur, target, 2 as std::ffi::c_int);
                if list.is_null() {
                    list = tmp;
                    listParent = (*cur).parent as xmlNodePtr;
                } else if level == lastLevel {
                    xmlAddNextSibling(last, tmp);
                } else {
                    xmlAddChild(last, tmp);
                    lastLevel = level;
                }
                last = tmp;
                if index2 > 1 as std::ffi::c_int {
                    end = xmlXIncludeGetNthChild(cur, index2 - 1 as std::ffi::c_int);
                    index2 = 0 as std::ffi::c_int;
                }
                if cur == start && index1 > 1 as std::ffi::c_int {
                    cur = xmlXIncludeGetNthChild(cur, index1 - 1 as std::ffi::c_int);
                    index1 = 0 as std::ffi::c_int;
                } else {
                    cur = (*cur).children as xmlNodePtr;
                }
                level += 1;
            }
        } else {
            if cur == start {
                if (*cur).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*cur).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    let mut content_0: *const xmlChar = (*cur).content;
                    if content_0.is_null() {
                        tmp = xmlNewTextLen(NULL as *const xmlChar, 0 as std::ffi::c_int);
                    } else {
                        if index1 > 1 as std::ffi::c_int {
                            content_0 = content_0.offset((index1 - 1 as std::ffi::c_int) as isize);
                            index1 = 0 as std::ffi::c_int;
                        }
                        tmp = xmlNewText(content_0);
                    }
                    list = tmp;
                    last = list;
                    listParent = (*cur).parent as xmlNodePtr;
                } else {
                    tmp = xmlDocCopyNode(cur, target, 2 as std::ffi::c_int);
                    last = tmp;
                    list = last;
                    listParent = (*cur).parent as xmlNodePtr;
                    if index1 > 1 as std::ffi::c_int {
                        cur = xmlXIncludeGetNthChild(cur, index1 - 1 as std::ffi::c_int);
                        lastLevel = 1 as std::ffi::c_int;
                        level = lastLevel;
                        index1 = 0 as std::ffi::c_int;
                        continue;
                    }
                }
            } else {
                tmp = NULL as xmlNodePtr;
                match (*cur).type_0 as std::ffi::c_uint {
                    14 | 15 | 16 | 6 => {}
                    17 => {}
                    19 | 20 => {}
                    2 => {}
                    _ => {
                        tmp = xmlDocCopyNode(cur, target, 2 as std::ffi::c_int);
                    }
                }
                if !tmp.is_null() {
                    if level == lastLevel {
                        xmlAddNextSibling(last, tmp);
                    } else {
                        xmlAddChild(last, tmp);
                        lastLevel = level;
                    }
                    last = tmp;
                }
            }
            cur = xmlXPtrAdvanceNode(cur, &mut level);
            if endFlag != 0 && level >= endLevel {
                break;
            }
        }
    }
    return list;
}
#[c2rust::src_loc = "1123:1"]
unsafe extern "C" fn xmlXIncludeCopyXPointer(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut target: xmlDocPtr,
    mut source: xmlDocPtr,
    mut obj: xmlXPathObjectPtr,
) -> xmlNodePtr {
    let mut list: xmlNodePtr = NULL as xmlNodePtr;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    let mut i: std::ffi::c_int = 0;
    if source.is_null() {
        source = (*ctxt).doc;
    }
    if ctxt.is_null() || target.is_null() || source.is_null() || obj.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*obj).type_0 as std::ffi::c_uint {
        1 => {
            let mut set: xmlNodeSetPtr = (*obj).nodesetval;
            if set.is_null() {
                return 0 as xmlNodePtr;
            }
            let mut current_block_22: u64;
            i = 0 as std::ffi::c_int;
            while i < (*set).nodeNr {
                if !(*((*set).nodeTab).offset(i as isize)).is_null() {
                    match (**((*set).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint {
                        19 => {
                            current_block_22 = 1841672684692190573;
                            match current_block_22 {
                                4775909272756257391 => {
                                    if last.is_null() {
                                        last = xmlXIncludeCopyNode(
                                            ctxt,
                                            target,
                                            source,
                                            *((*set).nodeTab).offset(i as isize),
                                        );
                                        list = last;
                                    } else {
                                        xmlAddNextSibling(
                                            last,
                                            xmlXIncludeCopyNode(
                                                ctxt,
                                                target,
                                                source,
                                                *((*set).nodeTab).offset(i as isize),
                                            ),
                                        );
                                        if !((*last).next).is_null() {
                                            last = (*last).next as xmlNodePtr;
                                        }
                                    }
                                }
                                _ => {
                                    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                                    let mut cur: xmlNodePtr = *((*set).nodeTab).offset(i as isize);
                                    cur = (*cur).next as xmlNodePtr;
                                    while !cur.is_null() {
                                        match (*cur).type_0 as std::ffi::c_uint {
                                            3 | 4 | 1 | 5 | 6 | 7 | 8 => {}
                                            _ => {
                                                break;
                                            }
                                        }
                                        tmp = xmlXIncludeCopyNode(ctxt, target, source, cur);
                                        if last.is_null() {
                                            last = tmp;
                                            list = last;
                                        } else {
                                            xmlAddNextSibling(last, tmp);
                                            last = tmp;
                                        }
                                        cur = (*cur).next as xmlNodePtr;
                                    }
                                }
                            }
                        }
                        2 | 18 | 10 | 11 | 12 | 14 | 15 | 16 | 17 => {}
                        3 | 4 | 1 | 5 | 6 | 7 | 8 | 9 | 13 | 21 | 20 | _ => {
                            current_block_22 = 4775909272756257391;
                            match current_block_22 {
                                4775909272756257391 => {
                                    if last.is_null() {
                                        last = xmlXIncludeCopyNode(
                                            ctxt,
                                            target,
                                            source,
                                            *((*set).nodeTab).offset(i as isize),
                                        );
                                        list = last;
                                    } else {
                                        xmlAddNextSibling(
                                            last,
                                            xmlXIncludeCopyNode(
                                                ctxt,
                                                target,
                                                source,
                                                *((*set).nodeTab).offset(i as isize),
                                            ),
                                        );
                                        if !((*last).next).is_null() {
                                            last = (*last).next as xmlNodePtr;
                                        }
                                    }
                                }
                                _ => {
                                    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                                    let mut cur: xmlNodePtr = *((*set).nodeTab).offset(i as isize);
                                    cur = (*cur).next as xmlNodePtr;
                                    while !cur.is_null() {
                                        match (*cur).type_0 as std::ffi::c_uint {
                                            3 | 4 | 1 | 5 | 6 | 7 | 8 => {}
                                            _ => {
                                                break;
                                            }
                                        }
                                        tmp = xmlXIncludeCopyNode(ctxt, target, source, cur);
                                        if last.is_null() {
                                            last = tmp;
                                            list = last;
                                        } else {
                                            xmlAddNextSibling(last, tmp);
                                            last = tmp;
                                        }
                                        cur = (*cur).next as xmlNodePtr;
                                    }
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
        }
        7 => {
            let mut set_0: xmlLocationSetPtr = (*obj).user as xmlLocationSetPtr;
            if set_0.is_null() {
                return 0 as xmlNodePtr;
            }
            i = 0 as std::ffi::c_int;
            while i < (*set_0).locNr {
                if last.is_null() {
                    last = xmlXIncludeCopyXPointer(
                        ctxt,
                        target,
                        source,
                        *((*set_0).locTab).offset(i as isize),
                    );
                    list = last;
                } else {
                    xmlAddNextSibling(
                        last,
                        xmlXIncludeCopyXPointer(
                            ctxt,
                            target,
                            source,
                            *((*set_0).locTab).offset(i as isize),
                        ),
                    );
                }
                if !last.is_null() {
                    while !((*last).next).is_null() {
                        last = (*last).next as xmlNodePtr;
                    }
                }
                i += 1;
            }
        }
        6 => return xmlXIncludeCopyRange(ctxt, target, source, obj),
        5 | _ => {}
    }
    return list;
}
#[c2rust::src_loc = "1263:1"]
unsafe extern "C" fn xmlXIncludeMergeEntity(
    mut payload: *mut std::ffi::c_void,
    mut vdata: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut current_block: u64;
    let mut ent: xmlEntityPtr = payload as xmlEntityPtr;
    let mut data: xmlXIncludeMergeDataPtr = vdata as xmlXIncludeMergeDataPtr;
    let mut ret: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut prev: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    if ent.is_null() || data.is_null() {
        return;
    }
    ctxt = (*data).ctxt;
    doc = (*data).doc;
    if ctxt.is_null() || doc.is_null() {
        return;
    }
    match (*ent).etype as std::ffi::c_uint {
        4 | 5 | 6 => return,
        1 | 2 | 3 | _ => {}
    }
    ret = xmlAddDocEntity(
        doc,
        (*ent).name,
        (*ent).etype as std::ffi::c_int,
        (*ent).ExternalID,
        (*ent).SystemID,
        (*ent).content,
    );
    if !ret.is_null() {
        if !((*ent).URI).is_null() {
            (*ret).URI = xmlStrdup((*ent).URI);
        }
    } else {
        prev = xmlGetDocEntity(doc as *const xmlDoc, (*ent).name);
        if !prev.is_null() {
            if (*ent).etype as std::ffi::c_uint != (*prev).etype as std::ffi::c_uint {
                current_block = 14063418974432366714;
            } else if !((*ent).SystemID).is_null() && !((*prev).SystemID).is_null() {
                if xmlStrEqual((*ent).SystemID, (*prev).SystemID) == 0 {
                    current_block = 14063418974432366714;
                } else {
                    current_block = 9828876828309294594;
                }
            } else if !((*ent).ExternalID).is_null() && !((*prev).ExternalID).is_null() {
                if xmlStrEqual((*ent).ExternalID, (*prev).ExternalID) == 0 {
                    current_block = 14063418974432366714;
                } else {
                    current_block = 9828876828309294594;
                }
            } else if !((*ent).content).is_null() && !((*prev).content).is_null() {
                if xmlStrEqual((*ent).content, (*prev).content) == 0 {
                    current_block = 14063418974432366714;
                } else {
                    current_block = 9828876828309294594;
                }
            } else {
                current_block = 14063418974432366714;
            }
            match current_block {
                9828876828309294594 => {}
                _ => {
                    match (*ent).etype as std::ffi::c_uint {
                        4 | 5 | 6 | 1 | 2 => return,
                        3 | _ => {}
                    }
                    xmlXIncludeErr(
                        ctxt,
                        ent as xmlNodePtr,
                        XML_XINCLUDE_ENTITY_DEF_MISMATCH as std::ffi::c_int,
                        b"mismatch in redefinition of entity %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*ent).name,
                    );
                    return;
                }
            }
        }
    };
}
#[c2rust::src_loc = "1342:1"]
unsafe extern "C" fn xmlXIncludeMergeEntities(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut doc: xmlDocPtr,
    mut from: xmlDocPtr,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut target: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut source: xmlDtdPtr = 0 as *mut xmlDtd;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if from.is_null() || ((*from).intSubset).is_null() {
        return 0 as std::ffi::c_int;
    }
    target = (*doc).intSubset as xmlDtdPtr;
    if target.is_null() {
        cur = xmlDocGetRootElement(doc as *const xmlDoc);
        if cur.is_null() {
            return -(1 as std::ffi::c_int);
        }
        target = xmlCreateIntSubset(
            doc,
            (*cur).name,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        if target.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    source = (*from).intSubset as xmlDtdPtr;
    if !source.is_null() && !((*source).entities).is_null() {
        let mut data: xmlXIncludeMergeData = _xmlXIncludeMergeData {
            doc: 0 as *mut xmlDoc,
            ctxt: 0 as *mut xmlXIncludeCtxt,
        };
        data.ctxt = ctxt;
        data.doc = doc;
        xmlHashScan(
            (*source).entities as xmlHashTablePtr,
            Some(
                xmlXIncludeMergeEntity
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            &mut data as *mut xmlXIncludeMergeData as *mut std::ffi::c_void,
        );
    }
    source = (*from).extSubset as xmlDtdPtr;
    if !source.is_null() && !((*source).entities).is_null() {
        let mut data_0: xmlXIncludeMergeData = _xmlXIncludeMergeData {
            doc: 0 as *mut xmlDoc,
            ctxt: 0 as *mut xmlXIncludeCtxt,
        };
        data_0.ctxt = ctxt;
        data_0.doc = doc;
        if xmlStrEqual((*target).ExternalID, (*source).ExternalID) == 0
            && xmlStrEqual((*target).SystemID, (*source).SystemID) == 0
        {
            xmlHashScan(
                (*source).entities as xmlHashTablePtr,
                Some(
                    xmlXIncludeMergeEntity
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *mut std::ffi::c_void,
                            *const xmlChar,
                        ) -> (),
                ),
                &mut data_0 as *mut xmlXIncludeMergeData as *mut std::ffi::c_void,
            );
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1403:1"]
unsafe extern "C" fn xmlXIncludeLoadDoc(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut url: *const xmlChar,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut fragment: *mut xmlChar = NULL as *mut xmlChar;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut saveFlags: std::ffi::c_int = 0;
    uri = xmlParseURI(url as *const std::ffi::c_char);
    if uri.is_null() {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            url,
        );
        return -(1 as std::ffi::c_int);
    }
    if !((*uri).fragment).is_null() {
        fragment = (*uri).fragment as *mut xmlChar;
        (*uri).fragment = NULL as *mut std::ffi::c_char;
    }
    if !((*ctxt).incTab).is_null()
        && !(*((*ctxt).incTab).offset(nr as isize)).is_null()
        && !((**((*ctxt).incTab).offset(nr as isize)).fragment).is_null()
    {
        if !fragment.is_null() {
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
        }
        fragment = xmlStrdup((**((*ctxt).incTab).offset(nr as isize)).fragment);
    }
    URL = xmlSaveUri(uri);
    xmlFreeURI(uri);
    if URL.is_null() {
        if !((*ctxt).incTab).is_null() {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_HREF_URI as std::ffi::c_int,
                b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
                url,
            );
        } else {
            xmlXIncludeErr(
                ctxt,
                NULL as xmlNodePtr,
                XML_XINCLUDE_HREF_URI as std::ffi::c_int,
                b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
                url,
            );
        }
        if !fragment.is_null() {
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
        }
        return -(1 as std::ffi::c_int);
    }
    if *URL.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
        || *URL.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
        || !((*ctxt).doc).is_null() && xmlStrEqual(URL, (*(*ctxt).doc).URL) != 0
    {
        doc = NULL as xmlDocPtr;
    } else {
        i = 0 as std::ffi::c_int;
        loop {
            if !(i < (*ctxt).incNr) {
                current_block = 2232869372362427478;
                break;
            }
            if xmlStrEqual(URL, (**((*ctxt).incTab).offset(i as isize)).URI) != 0
                && !((**((*ctxt).incTab).offset(i as isize)).doc).is_null()
            {
                doc = (**((*ctxt).incTab).offset(i as isize)).doc;
                current_block = 4207246048270184707;
                break;
            } else {
                i += 1;
            }
        }
        match current_block {
            4207246048270184707 => {}
            _ => {
                saveFlags = (*ctxt).parseFlags;
                if !fragment.is_null() {
                    (*ctxt).parseFlags |= XML_PARSE_NOENT as std::ffi::c_int;
                }
                doc = xmlXIncludeParseFile(ctxt, URL as *const std::ffi::c_char);
                (*ctxt).parseFlags = saveFlags;
                if doc.is_null() {
                    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                    if !fragment.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            fragment as *mut std::ffi::c_void,
                        );
                    }
                    return -(1 as std::ffi::c_int);
                }
                let ref mut fresh11 = (**((*ctxt).incTab).offset(nr as isize)).doc;
                *fresh11 = doc;
                if xmlStrEqual(URL, (*doc).URL) == 0 {
                    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                    URL = xmlStrdup((*doc).URL);
                }
                i = nr + 1 as std::ffi::c_int;
                while i < (*ctxt).incNr {
                    if xmlStrEqual(URL, (**((*ctxt).incTab).offset(i as isize)).URI) != 0 {
                        let ref mut fresh12 = (**((*ctxt).incTab).offset(nr as isize)).count;
                        *fresh12 += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                xmlXIncludeMergeEntities(ctxt, (*ctxt).doc, doc);
                xmlXIncludeRecurseDoc(ctxt, doc, URL as xmlURL);
            }
        }
    }
    if fragment.is_null() {
        if doc.is_null() {
            let ref mut fresh13 = (**((*ctxt).incTab).offset(nr as isize)).inc;
            *fresh13 = xmlCopyNodeList((*(*ctxt).doc).children as xmlNodePtr);
        } else {
            let ref mut fresh14 = (**((*ctxt).incTab).offset(nr as isize)).inc;
            *fresh14 =
                xmlXIncludeCopyNodeList(ctxt, (*ctxt).doc, doc, (*doc).children as xmlNodePtr);
        }
    } else {
        let mut xptr: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
        let mut xptrctxt: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
        let mut set: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
        if doc.is_null() {
            xptrctxt = xmlXPtrNewContext(
                (*ctxt).doc,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                NULL as xmlNodePtr,
            );
        } else {
            xptrctxt = xmlXPtrNewContext(doc, NULL as xmlNodePtr, NULL as xmlNodePtr);
        }
        if xptrctxt.is_null() {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_XPTR_FAILED as std::ffi::c_int,
                b"could not create XPointer context\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
            );
            xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        xptr = xmlXPtrEval(fragment, xptrctxt);
        if xptr.is_null() {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_XPTR_FAILED as std::ffi::c_int,
                b"XPointer evaluation failed: #%s\n\0" as *const u8 as *const std::ffi::c_char,
                fragment,
            );
            xmlXPathFreeContext(xptrctxt);
            xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
            xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        match (*xptr).type_0 as std::ffi::c_uint {
            0 | 2 | 3 | 4 | 5 | 8 | 9 => {
                xmlXIncludeErr(
                    ctxt,
                    (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                    XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                    b"XPointer is not a range: #%s\n\0" as *const u8 as *const std::ffi::c_char,
                    fragment,
                );
                xmlXPathFreeContext(xptrctxt);
                xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
                return -(1 as std::ffi::c_int);
            }
            1 => {
                if ((*xptr).nodesetval).is_null()
                    || (*(*xptr).nodesetval).nodeNr <= 0 as std::ffi::c_int
                {
                    xmlXPathFreeContext(xptrctxt);
                    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                    xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
                    return -(1 as std::ffi::c_int);
                }
            }
            6 | 7 | _ => {}
        }
        set = (*xptr).nodesetval;
        if !set.is_null() {
            let mut current_block_94: u64;
            i = 0 as std::ffi::c_int;
            while i < (*set).nodeNr {
                if !(*((*set).nodeTab).offset(i as isize)).is_null() {
                    match (**((*set).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint {
                        2 => {
                            current_block_94 = 11267958224857890412;
                            match current_block_94 {
                                11267958224857890412 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects an attribute: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh15 = *((*set).nodeTab).offset(i as isize);
                                    *fresh15 = NULL as xmlNodePtr;
                                }
                                8201961391312331629 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects a namespace: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh16 = *((*set).nodeTab).offset(i as isize);
                                    *fresh16 = NULL as xmlNodePtr;
                                }
                                _ => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects unexpected nodes: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh17 = *((*set).nodeTab).offset(i as isize);
                                    *fresh17 = NULL as xmlNodePtr;
                                    let ref mut fresh18 = *((*set).nodeTab).offset(i as isize);
                                    *fresh18 = NULL as xmlNodePtr;
                                }
                            }
                        }
                        18 => {
                            current_block_94 = 8201961391312331629;
                            match current_block_94 {
                                11267958224857890412 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects an attribute: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh15 = *((*set).nodeTab).offset(i as isize);
                                    *fresh15 = NULL as xmlNodePtr;
                                }
                                8201961391312331629 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects a namespace: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh16 = *((*set).nodeTab).offset(i as isize);
                                    *fresh16 = NULL as xmlNodePtr;
                                }
                                _ => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects unexpected nodes: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh17 = *((*set).nodeTab).offset(i as isize);
                                    *fresh17 = NULL as xmlNodePtr;
                                    let ref mut fresh18 = *((*set).nodeTab).offset(i as isize);
                                    *fresh18 = NULL as xmlNodePtr;
                                }
                            }
                        }
                        10 | 11 | 12 | 14 | 15 | 16 | 17 | 19 | 20 => {
                            current_block_94 = 8474092838625884434;
                            match current_block_94 {
                                11267958224857890412 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects an attribute: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh15 = *((*set).nodeTab).offset(i as isize);
                                    *fresh15 = NULL as xmlNodePtr;
                                }
                                8201961391312331629 => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects a namespace: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh16 = *((*set).nodeTab).offset(i as isize);
                                    *fresh16 = NULL as xmlNodePtr;
                                }
                                _ => {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_XPTR_RESULT as std::ffi::c_int,
                                        b"XPointer selects unexpected nodes: #%s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        fragment,
                                    );
                                    let ref mut fresh17 = *((*set).nodeTab).offset(i as isize);
                                    *fresh17 = NULL as xmlNodePtr;
                                    let ref mut fresh18 = *((*set).nodeTab).offset(i as isize);
                                    *fresh18 = NULL as xmlNodePtr;
                                }
                            }
                        }
                        1 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 13 | 21 | _ => {}
                    }
                }
                i += 1;
            }
        }
        if doc.is_null() {
            let ref mut fresh19 = (**((*ctxt).incTab).offset(nr as isize)).xptr;
            *fresh19 = xptr;
            let ref mut fresh20 = (**((*ctxt).incTab).offset(nr as isize)).inc;
            *fresh20 = NULL as xmlNodePtr;
        } else {
            let ref mut fresh21 = (**((*ctxt).incTab).offset(nr as isize)).inc;
            *fresh21 = xmlXIncludeCopyXPointer(ctxt, (*ctxt).doc, doc, xptr);
            xmlXPathFreeObject(xptr);
        }
        xmlXPathFreeContext(xptrctxt);
        xmlFree.expect("non-null function pointer")(fragment as *mut std::ffi::c_void);
    }
    if !doc.is_null()
        && !URL.is_null()
        && (*ctxt).parseFlags & XML_PARSE_NOBASEFIX as std::ffi::c_int == 0
        && (*doc).parseFlags & XML_PARSE_NOBASEFIX as std::ffi::c_int == 0
    {
        let mut node: xmlNodePtr = 0 as *mut xmlNode;
        let mut base: *mut xmlChar = 0 as *mut xmlChar;
        let mut curBase: *mut xmlChar = 0 as *mut xmlChar;
        base = xmlGetNsProp(
            (**((*ctxt).incTab).offset(nr as isize)).ref_0 as *const xmlNode,
            b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
        );
        if base.is_null() {
            curBase = xmlBuildRelativeURI(URL, (*ctxt).base);
            if curBase.is_null() {
                xmlXIncludeErr(
                    ctxt,
                    (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                    XML_XINCLUDE_HREF_URI as std::ffi::c_int,
                    b"trying to build relative URI from %s\n\0" as *const u8
                        as *const std::ffi::c_char,
                    URL,
                );
            } else if (xmlStrchr(curBase, '/' as i32 as xmlChar)).is_null() {
                xmlFree.expect("non-null function pointer")(curBase as *mut std::ffi::c_void);
            } else {
                base = curBase;
            }
        }
        if !base.is_null() {
            node = (**((*ctxt).incTab).offset(nr as isize)).inc;
            while !node.is_null() {
                if (*node).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    curBase = xmlNodeGetBase((*node).doc, node as *const xmlNode);
                    if curBase.is_null() {
                        xmlNodeSetBase(node, base);
                    } else {
                        if xmlStrEqual(curBase, (*(*node).doc).URL) != 0 {
                            xmlNodeSetBase(node, base);
                        } else {
                            let mut xmlBase: *mut xmlChar = 0 as *mut xmlChar;
                            xmlBase = xmlGetNsProp(
                                node as *const xmlNode,
                                b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
                            );
                            if !xmlBase.is_null() {
                                let mut relBase: *mut xmlChar = 0 as *mut xmlChar;
                                relBase = xmlBuildURI(xmlBase, base);
                                if relBase.is_null() {
                                    xmlXIncludeErr(
                                        ctxt,
                                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                        XML_XINCLUDE_HREF_URI as std::ffi::c_int,
                                        b"trying to rebuild base from %s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        xmlBase,
                                    );
                                } else {
                                    xmlNodeSetBase(node, relBase);
                                    xmlFree.expect("non-null function pointer")(
                                        relBase as *mut std::ffi::c_void,
                                    );
                                }
                                xmlFree.expect("non-null function pointer")(
                                    xmlBase as *mut std::ffi::c_void,
                                );
                            }
                        }
                        xmlFree.expect("non-null function pointer")(
                            curBase as *mut std::ffi::c_void,
                        );
                    }
                }
                node = (*node).next as xmlNodePtr;
            }
            xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
        }
    }
    if nr < (*ctxt).incNr
        && !((**((*ctxt).incTab).offset(nr as isize)).doc).is_null()
        && (**((*ctxt).incTab).offset(nr as isize)).count <= 1 as std::ffi::c_int
    {
        xmlFreeDoc((**((*ctxt).incTab).offset(nr as isize)).doc);
        let ref mut fresh22 = (**((*ctxt).incTab).offset(nr as isize)).doc;
        *fresh22 = NULL as xmlDocPtr;
    }
    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1796:1"]
unsafe extern "C" fn xmlXIncludeLoadTxt(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut url: *const xmlChar,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut i: std::ffi::c_int = 0;
    let mut encoding: *mut xmlChar = NULL as *mut xmlChar;
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    let mut pctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut xinclude_multibyte_fallback_used: std::ffi::c_int = 0 as std::ffi::c_int;
    uri = xmlParseURI(url as *const std::ffi::c_char);
    if uri.is_null() {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            url,
        );
        return -(1 as std::ffi::c_int);
    }
    if !((*uri).fragment).is_null() {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_TEXT_FRAGMENT as std::ffi::c_int,
            b"fragment identifier forbidden for text: %s\n\0" as *const u8
                as *const std::ffi::c_char,
            (*uri).fragment as *const xmlChar,
        );
        xmlFreeURI(uri);
        return -(1 as std::ffi::c_int);
    }
    URL = xmlSaveUri(uri);
    xmlFreeURI(uri);
    if URL.is_null() {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"invalid value URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            url,
        );
        return -(1 as std::ffi::c_int);
    }
    if *URL.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_TEXT_DOCUMENT as std::ffi::c_int,
            b"text serialization of document not available\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
        );
        xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    i = 0 as std::ffi::c_int;
    loop {
        if !(i < (*ctxt).txtNr) {
            current_block = 5783071609795492627;
            break;
        }
        if xmlStrEqual(
            URL,
            *((*ctxt).txturlTab).offset(i as isize) as *const xmlChar,
        ) != 0
        {
            node = xmlCopyNode(*((*ctxt).txtTab).offset(i as isize), 1 as std::ffi::c_int);
            current_block = 11000617954613028288;
            break;
        } else {
            i += 1;
        }
    }
    match current_block {
        5783071609795492627 => {
            if !(*((*ctxt).incTab).offset(nr as isize)).is_null()
                && !((**((*ctxt).incTab).offset(nr as isize)).ref_0).is_null()
            {
                encoding = xmlGetProp(
                    (**((*ctxt).incTab).offset(nr as isize)).ref_0 as *const xmlNode,
                    XINCLUDE_PARSE_ENCODING.as_ptr() as *const xmlChar,
                );
            }
            if !encoding.is_null() {
                enc = xmlParseCharEncoding(encoding as *const std::ffi::c_char);
                if enc as std::ffi::c_int == XML_CHAR_ENCODING_ERROR as std::ffi::c_int {
                    xmlXIncludeErr(
                        ctxt,
                        (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                        XML_XINCLUDE_UNKNOWN_ENCODING as std::ffi::c_int,
                        b"encoding %s not supported\n\0" as *const u8 as *const std::ffi::c_char,
                        encoding,
                    );
                    xmlFree.expect("non-null function pointer")(encoding as *mut std::ffi::c_void);
                    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                    return -(1 as std::ffi::c_int);
                }
                xmlFree.expect("non-null function pointer")(encoding as *mut std::ffi::c_void);
            }
            pctxt = xmlNewParserCtxt();
            inputStream = xmlLoadExternalEntity(
                URL as *const std::ffi::c_char,
                NULL as *const std::ffi::c_char,
                pctxt,
            );
            if inputStream.is_null() {
                xmlFreeParserCtxt(pctxt);
                xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                return -(1 as std::ffi::c_int);
            }
            buf = (*inputStream).buf;
            if buf.is_null() {
                xmlFreeInputStream(inputStream);
                xmlFreeParserCtxt(pctxt);
                xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
                return -(1 as std::ffi::c_int);
            }
            if !((*buf).encoder).is_null() {
                xmlCharEncCloseFunc((*buf).encoder as *mut xmlCharEncodingHandler);
            }
            (*buf).encoder = xmlGetCharEncodingHandler(enc);
            node = xmlNewText(NULL as *const xmlChar);
            's_215: while xmlParserInputBufferRead(buf, 128 as std::ffi::c_int)
                > 0 as std::ffi::c_int
            {
                let mut len: std::ffi::c_int = 0;
                let mut content: *const xmlChar = 0 as *const xmlChar;
                content = xmlBufContent((*buf).buffer as *const xmlBuf);
                len = xmlBufLength((*buf).buffer) as std::ffi::c_int;
                i = 0 as std::ffi::c_int;
                while i < len {
                    let mut cur: std::ffi::c_int = 0;
                    let mut l: std::ffi::c_int = 0;
                    cur = xmlStringCurrentChar(
                        NULL as xmlParserCtxtPtr,
                        &*content.offset(i as isize),
                        &mut l,
                    );
                    if if cur < 0x100 as std::ffi::c_int {
                        (0x9 as std::ffi::c_int <= cur && cur <= 0xa as std::ffi::c_int
                            || cur == 0xd as std::ffi::c_int
                            || 0x20 as std::ffi::c_int <= cur)
                            as std::ffi::c_int
                    } else {
                        (0x100 as std::ffi::c_int <= cur && cur <= 0xd7ff as std::ffi::c_int
                            || 0xe000 as std::ffi::c_int <= cur && cur <= 0xfffd as std::ffi::c_int
                            || 0x10000 as std::ffi::c_int <= cur
                                && cur <= 0x10ffff as std::ffi::c_int)
                            as std::ffi::c_int
                    } == 0
                    {
                        if len - i < 4 as std::ffi::c_int && xinclude_multibyte_fallback_used == 0 {
                            xinclude_multibyte_fallback_used = 1 as std::ffi::c_int;
                            xmlBufShrink((*buf).buffer, i as size_t);
                            continue 's_215;
                        } else {
                            xmlXIncludeErr(
                                ctxt,
                                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                                XML_XINCLUDE_INVALID_CHAR as std::ffi::c_int,
                                b"%s contains invalid char\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                URL,
                            );
                            xmlFreeParserInputBuffer(buf);
                            xmlFree.expect("non-null function pointer")(
                                URL as *mut std::ffi::c_void,
                            );
                            return -(1 as std::ffi::c_int);
                        }
                    } else {
                        xinclude_multibyte_fallback_used = 0 as std::ffi::c_int;
                        xmlNodeAddContentLen(node, &*content.offset(i as isize), l);
                        i += l;
                    }
                }
                xmlBufShrink((*buf).buffer, len as size_t);
            }
            xmlFreeParserCtxt(pctxt);
            xmlXIncludeAddTxt(ctxt, node, URL as xmlURL);
            xmlFreeInputStream(inputStream);
        }
        _ => {}
    }
    let ref mut fresh23 = (**((*ctxt).incTab).offset(nr as isize)).inc;
    *fresh23 = node;
    xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1962:1"]
unsafe extern "C" fn xmlXIncludeLoadFallback(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut fallback: xmlNodePtr,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut newctxt: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if fallback.is_null()
        || (*fallback).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || ctxt.is_null()
    {
        return -(1 as std::ffi::c_int);
    }
    if !((*fallback).children).is_null() {
        newctxt = xmlXIncludeNewContext((*ctxt).doc);
        if newctxt.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*newctxt)._private = (*ctxt)._private;
        (*newctxt).base = xmlStrdup((*ctxt).base);
        xmlXIncludeSetFlags(newctxt, (*ctxt).parseFlags);
        ret = xmlXIncludeDoProcess(newctxt, (*ctxt).doc, (*fallback).children as xmlNodePtr);
        if (*ctxt).nbErrors > 0 as std::ffi::c_int {
            ret = -(1 as std::ffi::c_int);
        } else if ret > 0 as std::ffi::c_int {
            ret = 0 as std::ffi::c_int;
        }
        xmlXIncludeFreeContext(newctxt);
        let ref mut fresh24 = (**((*ctxt).incTab).offset(nr as isize)).inc;
        *fresh24 = xmlDocCopyNodeList((*ctxt).doc, (*fallback).children as xmlNodePtr);
    } else {
        let ref mut fresh25 = (**((*ctxt).incTab).offset(nr as isize)).inc;
        *fresh25 = NULL as xmlNodePtr;
        (**((*ctxt).incTab).offset(nr as isize)).emptyFb = 1 as std::ffi::c_int;
    }
    return ret;
}
#[c2rust::src_loc = "2013:1"]
unsafe extern "C" fn xmlXIncludePreProcessNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlNodePtr {
    xmlXIncludeAddNode(ctxt, node);
    return 0 as xmlNodePtr;
}
#[c2rust::src_loc = "2028:1"]
unsafe extern "C" fn xmlXIncludeLoadNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut href: *mut xmlChar = 0 as *mut xmlChar;
    let mut parse: *mut xmlChar = 0 as *mut xmlChar;
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut oldBase: *mut xmlChar = 0 as *mut xmlChar;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    let mut xml: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if nr < 0 as std::ffi::c_int || nr >= (*ctxt).incNr {
        return -(1 as std::ffi::c_int);
    }
    cur = (**((*ctxt).incTab).offset(nr as isize)).ref_0;
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    href = xmlXIncludeGetProp(ctxt, cur, XINCLUDE_HREF.as_ptr() as *const xmlChar);
    if href.is_null() {
        href = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        if href.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    parse = xmlXIncludeGetProp(ctxt, cur, XINCLUDE_PARSE.as_ptr() as *const xmlChar);
    if !parse.is_null() {
        if xmlStrEqual(parse, XINCLUDE_PARSE_XML.as_ptr() as *const xmlChar) != 0 {
            xml = 1 as std::ffi::c_int;
        } else if xmlStrEqual(parse, XINCLUDE_PARSE_TEXT.as_ptr() as *const xmlChar) != 0 {
            xml = 0 as std::ffi::c_int;
        } else {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_PARSE_VALUE as std::ffi::c_int,
                b"invalid value %s for 'parse'\n\0" as *const u8 as *const std::ffi::c_char,
                parse,
            );
            if !href.is_null() {
                xmlFree.expect("non-null function pointer")(href as *mut std::ffi::c_void);
            }
            if !parse.is_null() {
                xmlFree.expect("non-null function pointer")(parse as *mut std::ffi::c_void);
            }
            return -(1 as std::ffi::c_int);
        }
    }
    base = xmlNodeGetBase((*ctxt).doc as *const xmlDoc, cur as *const xmlNode);
    if base.is_null() {
        URI = xmlBuildURI(href, (*(*ctxt).doc).URL);
    } else {
        URI = xmlBuildURI(href, base);
    }
    if URI.is_null() {
        let mut escbase: *mut xmlChar = 0 as *mut xmlChar;
        let mut eschref: *mut xmlChar = 0 as *mut xmlChar;
        escbase = xmlURIEscape(base);
        eschref = xmlURIEscape(href);
        URI = xmlBuildURI(eschref, escbase);
        if !escbase.is_null() {
            xmlFree.expect("non-null function pointer")(escbase as *mut std::ffi::c_void);
        }
        if !eschref.is_null() {
            xmlFree.expect("non-null function pointer")(eschref as *mut std::ffi::c_void);
        }
    }
    if URI.is_null() {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_HREF_URI as std::ffi::c_int,
            b"failed build URL\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
        );
        if !parse.is_null() {
            xmlFree.expect("non-null function pointer")(parse as *mut std::ffi::c_void);
        }
        if !href.is_null() {
            xmlFree.expect("non-null function pointer")(href as *mut std::ffi::c_void);
        }
        if !base.is_null() {
            xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
        }
        return -(1 as std::ffi::c_int);
    }
    oldBase = (*ctxt).base;
    (*ctxt).base = base;
    if xml != 0 {
        ret = xmlXIncludeLoadDoc(ctxt, URI, nr);
    } else {
        ret = xmlXIncludeLoadTxt(ctxt, URI, nr);
    }
    (*ctxt).base = oldBase;
    if ret < 0 as std::ffi::c_int {
        let mut children: xmlNodePtr = 0 as *mut xmlNode;
        children = (*cur).children as xmlNodePtr;
        while !children.is_null() {
            if (*children).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && !((*children).ns).is_null()
                && xmlStrEqual(
                    (*children).name,
                    XINCLUDE_FALLBACK.as_ptr() as *const xmlChar,
                ) != 0
                && (xmlStrEqual(
                    (*(*children).ns).href,
                    XINCLUDE_NS.as_ptr() as *const xmlChar,
                ) != 0
                    || xmlStrEqual(
                        (*(*children).ns).href,
                        XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
                    ) != 0)
            {
                ret = xmlXIncludeLoadFallback(ctxt, children, nr);
                if ret == 0 as std::ffi::c_int {
                    break;
                }
            }
            children = (*children).next as xmlNodePtr;
        }
    }
    if ret < 0 as std::ffi::c_int {
        xmlXIncludeErr(
            ctxt,
            (**((*ctxt).incTab).offset(nr as isize)).ref_0,
            XML_XINCLUDE_NO_FALLBACK as std::ffi::c_int,
            b"could not load %s, and no fallback was found\n\0" as *const u8
                as *const std::ffi::c_char,
            URI,
        );
    }
    if !URI.is_null() {
        xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
    }
    if !parse.is_null() {
        xmlFree.expect("non-null function pointer")(parse as *mut std::ffi::c_void);
    }
    if !href.is_null() {
        xmlFree.expect("non-null function pointer")(href as *mut std::ffi::c_void);
    }
    if !base.is_null() {
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2185:1"]
unsafe extern "C" fn xmlXIncludeIncludeNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut nr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut end: xmlNodePtr = 0 as *mut xmlNode;
    let mut list: xmlNodePtr = 0 as *mut xmlNode;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if nr < 0 as std::ffi::c_int || nr >= (*ctxt).incNr {
        return -(1 as std::ffi::c_int);
    }
    cur = (**((*ctxt).incTab).offset(nr as isize)).ref_0;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if ((**((*ctxt).incTab).offset(nr as isize)).inc).is_null()
        && !((**((*ctxt).incTab).offset(nr as isize)).xptr).is_null()
    {
        let ref mut fresh26 = (**((*ctxt).incTab).offset(nr as isize)).inc;
        *fresh26 = xmlXIncludeCopyXPointer(
            ctxt,
            (*ctxt).doc,
            (*ctxt).doc,
            (**((*ctxt).incTab).offset(nr as isize)).xptr,
        );
        xmlXPathFreeObject((**((*ctxt).incTab).offset(nr as isize)).xptr);
        let ref mut fresh27 = (**((*ctxt).incTab).offset(nr as isize)).xptr;
        *fresh27 = NULL as xmlXPathObjectPtr;
    }
    list = (**((*ctxt).incTab).offset(nr as isize)).inc;
    let ref mut fresh28 = (**((*ctxt).incTab).offset(nr as isize)).inc;
    *fresh28 = NULL as xmlNodePtr;
    if !((*cur).parent).is_null()
        && (*(*cur).parent).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        let mut nb_elem: std::ffi::c_int = 0 as std::ffi::c_int;
        tmp = list;
        while !tmp.is_null() {
            if (*tmp).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                nb_elem += 1;
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
        if nb_elem > 1 as std::ffi::c_int {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_MULTIPLE_ROOT as std::ffi::c_int,
                b"XInclude error: would result in multiple root nodes\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if (*ctxt).parseFlags & XML_PARSE_NOXINCNODE as std::ffi::c_int != 0 {
        while !list.is_null() {
            end = list;
            list = (*list).next as xmlNodePtr;
            xmlAddPrevSibling(cur, end);
        }
        xmlUnlinkNode(cur);
        xmlFreeNode(cur);
    } else {
        (*cur).type_0 = XML_XINCLUDE_START;
        end = xmlNewDocNode(
            (*cur).doc as xmlDocPtr,
            (*cur).ns as xmlNsPtr,
            (*cur).name,
            NULL as *const xmlChar,
        );
        if end.is_null() {
            xmlXIncludeErr(
                ctxt,
                (**((*ctxt).incTab).offset(nr as isize)).ref_0,
                XML_XINCLUDE_BUILD_FAILED as std::ffi::c_int,
                b"failed to build node\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
            );
            return -(1 as std::ffi::c_int);
        }
        (*end).type_0 = XML_XINCLUDE_END;
        xmlAddNextSibling(cur, end);
        while !list.is_null() {
            cur = list;
            list = (*list).next as xmlNodePtr;
            xmlAddPrevSibling(end, cur);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2285:1"]
unsafe extern "C" fn xmlXIncludeTestNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    if node.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if ((*node).ns).is_null() {
        return 0 as std::ffi::c_int;
    }
    if xmlStrEqual((*(*node).ns).href, XINCLUDE_NS.as_ptr() as *const xmlChar) != 0
        || xmlStrEqual(
            (*(*node).ns).href,
            XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
        ) != 0
    {
        if xmlStrEqual(
            (*(*node).ns).href,
            XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
        ) != 0
        {
            if (*ctxt).legacy == 0 as std::ffi::c_int {
                (*ctxt).legacy = 1 as std::ffi::c_int;
            }
        }
        if xmlStrEqual((*node).name, XINCLUDE_NODE.as_ptr() as *const xmlChar) != 0 {
            let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
            let mut nb_fallback: std::ffi::c_int = 0 as std::ffi::c_int;
            while !child.is_null() {
                if (*child).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && !((*child).ns).is_null()
                    && (xmlStrEqual((*(*child).ns).href, XINCLUDE_NS.as_ptr() as *const xmlChar)
                        != 0
                        || xmlStrEqual(
                            (*(*child).ns).href,
                            XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
                        ) != 0)
                {
                    if xmlStrEqual((*child).name, XINCLUDE_NODE.as_ptr() as *const xmlChar) != 0 {
                        xmlXIncludeErr(
                            ctxt,
                            node,
                            XML_XINCLUDE_INCLUDE_IN_INCLUDE as std::ffi::c_int,
                            b"%s has an 'include' child\n\0" as *const u8
                                as *const std::ffi::c_char,
                            XINCLUDE_NODE.as_ptr() as *const xmlChar,
                        );
                        return 0 as std::ffi::c_int;
                    }
                    if xmlStrEqual((*child).name, XINCLUDE_FALLBACK.as_ptr() as *const xmlChar) != 0
                    {
                        nb_fallback += 1;
                    }
                }
                child = (*child).next as xmlNodePtr;
            }
            if nb_fallback > 1 as std::ffi::c_int {
                xmlXIncludeErr(
                    ctxt,
                    node,
                    XML_XINCLUDE_FALLBACKS_IN_INCLUDE as std::ffi::c_int,
                    b"%s has multiple fallback children\n\0" as *const u8
                        as *const std::ffi::c_char,
                    XINCLUDE_NODE.as_ptr() as *const xmlChar,
                );
                return 0 as std::ffi::c_int;
            }
            return 1 as std::ffi::c_int;
        }
        if xmlStrEqual((*node).name, XINCLUDE_FALLBACK.as_ptr() as *const xmlChar) != 0 {
            if ((*node).parent).is_null()
                || (*(*node).parent).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || ((*(*node).parent).ns).is_null()
                || xmlStrEqual(
                    (*(*(*node).parent).ns).href,
                    XINCLUDE_NS.as_ptr() as *const xmlChar,
                ) == 0
                    && xmlStrEqual(
                        (*(*(*node).parent).ns).href,
                        XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
                    ) == 0
                || xmlStrEqual(
                    (*(*node).parent).name,
                    XINCLUDE_NODE.as_ptr() as *const xmlChar,
                ) == 0
            {
                xmlXIncludeErr(
                    ctxt,
                    node,
                    XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE as std::ffi::c_int,
                    b"%s is not the child of an 'include'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    XINCLUDE_FALLBACK.as_ptr() as *const xmlChar,
                );
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2363:1"]
unsafe extern "C" fn xmlXIncludeDoProcess(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut doc: xmlDocPtr,
    mut tree: xmlNodePtr,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut start: std::ffi::c_int = 0;
    if doc.is_null()
        || tree.is_null()
        || (*tree).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*doc).URL).is_null() {
        ret = xmlXIncludeURLPush(ctxt, (*doc).URL);
        if ret < 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
    }
    start = (*ctxt).incNr;
    cur = tree;
    if xmlXIncludeTestNode(ctxt, cur) == 1 as std::ffi::c_int {
        xmlXIncludePreProcessNode(ctxt, cur);
    }
    while !cur.is_null() && cur != (*tree).parent {
        if !((*cur).children).is_null()
            && (*(*cur).children).type_0 as std::ffi::c_uint
                != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
            && (*(*cur).children).type_0 as std::ffi::c_uint
                != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
            && (*(*cur).children).type_0 as std::ffi::c_uint
                != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*cur).children as xmlNodePtr;
            if xmlXIncludeTestNode(ctxt, cur) != 0 {
                xmlXIncludePreProcessNode(ctxt, cur);
            }
        } else if !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
            if xmlXIncludeTestNode(ctxt, cur) != 0 {
                xmlXIncludePreProcessNode(ctxt, cur);
            }
        } else {
            if cur == tree {
                break;
            }
            loop {
                cur = (*cur).parent as xmlNodePtr;
                if cur.is_null() || cur == (*tree).parent {
                    break;
                }
                if !((*cur).next).is_null() {
                    cur = (*cur).next as xmlNodePtr;
                    if xmlXIncludeTestNode(ctxt, cur) != 0 {
                        xmlXIncludePreProcessNode(ctxt, cur);
                    }
                    break;
                } else if cur.is_null() {
                    break;
                }
            }
        }
    }
    i = start;
    while i < (*ctxt).incNr {
        xmlXIncludeLoadNode(ctxt, i);
        ret += 1;
        i += 1;
    }
    i = (*ctxt).incBase;
    while i < (*ctxt).incNr {
        if !((**((*ctxt).incTab).offset(i as isize)).inc).is_null()
            || !((**((*ctxt).incTab).offset(i as isize)).xptr).is_null()
            || (**((*ctxt).incTab).offset(i as isize)).emptyFb != 0 as std::ffi::c_int
        {
            xmlXIncludeIncludeNode(ctxt, i);
        }
        i += 1;
    }
    if !((*doc).URL).is_null() {
        xmlXIncludeURLPop(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2457:1"]
pub unsafe extern "C" fn xmlXIncludeSetFlags(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut flags: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).parseFlags = flags;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2478:1"]
pub unsafe extern "C" fn xmlXIncludeProcessTreeFlagsData(
    mut tree: xmlNodePtr,
    mut flags: std::ffi::c_int,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if tree.is_null()
        || (*tree).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || ((*tree).doc).is_null()
    {
        return -(1 as std::ffi::c_int);
    }
    ctxt = xmlXIncludeNewContext((*tree).doc as xmlDocPtr);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt)._private = data;
    (*ctxt).base = xmlStrdup((*(*tree).doc).URL as *mut xmlChar);
    xmlXIncludeSetFlags(ctxt, flags);
    ret = xmlXIncludeDoProcess(ctxt, (*tree).doc as xmlDocPtr, tree);
    if ret >= 0 as std::ffi::c_int && (*ctxt).nbErrors > 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    }
    xmlXIncludeFreeContext(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2513:1"]
pub unsafe extern "C" fn xmlXIncludeProcessFlagsData(
    mut doc: xmlDocPtr,
    mut flags: std::ffi::c_int,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut tree: xmlNodePtr = 0 as *mut xmlNode;
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    tree = xmlDocGetRootElement(doc as *const xmlDoc);
    if tree.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlXIncludeProcessTreeFlagsData(tree, flags, data);
}
#[no_mangle]
#[c2rust::src_loc = "2535:1"]
pub unsafe extern "C" fn xmlXIncludeProcessFlags(
    mut doc: xmlDocPtr,
    mut flags: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlXIncludeProcessFlagsData(doc, flags, NULL as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2549:1"]
pub unsafe extern "C" fn xmlXIncludeProcess(mut doc: xmlDocPtr) -> std::ffi::c_int {
    return xmlXIncludeProcessFlags(doc, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2564:1"]
pub unsafe extern "C" fn xmlXIncludeProcessTreeFlags(
    mut tree: xmlNodePtr,
    mut flags: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlXIncludeCtxtPtr = 0 as *mut xmlXIncludeCtxt;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if tree.is_null()
        || (*tree).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || ((*tree).doc).is_null()
    {
        return -(1 as std::ffi::c_int);
    }
    ctxt = xmlXIncludeNewContext((*tree).doc as xmlDocPtr);
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).base = xmlNodeGetBase((*tree).doc, tree as *const xmlNode);
    xmlXIncludeSetFlags(ctxt, flags);
    ret = xmlXIncludeDoProcess(ctxt, (*tree).doc as xmlDocPtr, tree);
    if ret >= 0 as std::ffi::c_int && (*ctxt).nbErrors > 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    }
    xmlXIncludeFreeContext(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2594:1"]
pub unsafe extern "C" fn xmlXIncludeProcessTree(mut tree: xmlNodePtr) -> std::ffi::c_int {
    return xmlXIncludeProcessTreeFlags(tree, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2610:1"]
pub unsafe extern "C" fn xmlXIncludeProcessNode(
    mut ctxt: xmlXIncludeCtxtPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || ((*node).doc).is_null()
        || ctxt.is_null()
    {
        return -(1 as std::ffi::c_int);
    }
    ret = xmlXIncludeDoProcess(ctxt, (*node).doc as xmlDocPtr, node);
    if ret >= 0 as std::ffi::c_int && (*ctxt).nbErrors > 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    }
    return ret;
}
