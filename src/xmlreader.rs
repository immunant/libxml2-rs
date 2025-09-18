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
#[c2rust::header_src = "/usr/lib/clang/20/include/__stdarg_va_list.h:18"]
pub mod __stdarg_va_list_h {
    #[c2rust::src_loc = "12:1"]
    pub type va_list = __builtin_va_list;
    use super::internal::__builtin_va_list;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:18"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:18"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:31"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:31"]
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
        #[c2rust::src_loc = "169:11"]
        pub fn xmlParserInputBufferCreateFilename(
            URI: *const std::ffi::c_char,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "175:11"]
        pub fn xmlParserInputBufferCreateFd(
            fd: std::ffi::c_int,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "181:11"]
        pub fn xmlParserInputBufferCreateStatic(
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:31"]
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "457:8"]
    pub struct _xmlID {
        pub next: *mut _xmlID,
        pub value: *const xmlChar,
        pub attr: xmlAttrPtr,
        pub name: *const xmlChar,
        pub lineno: std::ffi::c_int,
        pub doc: *mut _xmlDoc,
    }
    #[c2rust::src_loc = "455:1"]
    pub type xmlID = _xmlID;
    #[c2rust::src_loc = "456:1"]
    pub type xmlIDPtr = *mut xmlID;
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
        #[c2rust::src_loc = "685:11"]
        pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "701:11"]
        pub fn xmlBufferCreate() -> xmlBufferPtr;
        #[c2rust::src_loc = "711:11"]
        pub fn xmlBufferFree(buf: xmlBufferPtr);
        #[c2rust::src_loc = "724:11"]
        pub fn xmlBufferCat(buf: xmlBufferPtr, str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "763:11"]
        pub fn xmlFreeDtd(cur: xmlDtdPtr);
        #[c2rust::src_loc = "775:11"]
        pub fn xmlFreeNs(cur: xmlNsPtr);
        #[c2rust::src_loc = "777:11"]
        pub fn xmlFreeNsList(cur: xmlNsPtr);
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "815:11"]
        pub fn xmlCopyDtd(dtd: xmlDtdPtr) -> xmlDtdPtr;
        #[c2rust::src_loc = "849:11"]
        pub fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "886:11"]
        pub fn xmlDocCopyNode(
            node: xmlNodePtr,
            doc: xmlDocPtr,
            recursive: std::ffi::c_int,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "913:11"]
        pub fn xmlGetLineNo(node: *const xmlNode) -> std::ffi::c_long;
        #[c2rust::src_loc = "925:11"]
        pub fn xmlIsBlankNode(node: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "986:11"]
        pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "1025:11"]
        pub fn xmlGetNoNsProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "1038:11"]
        pub fn xmlGetNsProp(
            node: *const xmlNode,
            name: *const xmlChar,
            nameSpace: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1049:11"]
        pub fn xmlNodeListGetString(
            doc: xmlDocPtr,
            list: *const xmlNode,
            inLine: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1081:11"]
        pub fn xmlBufGetNodeContent(buf: xmlBufPtr, cur: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "1085:11"]
        pub fn xmlNodeGetLang(cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1087:11"]
        pub fn xmlNodeGetSpacePreserve(cur: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "1097:11"]
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1198:11"]
        pub fn xmlNodeDump(
            buf: xmlBufferPtr,
            doc: xmlDocPtr,
            cur: xmlNodePtr,
            level: std::ffi::c_int,
            format: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:31"]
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
        #[c2rust::src_loc = "179:11"]
        pub fn xmlFindCharEncodingHandler(
            name: *const std::ffi::c_char,
        ) -> xmlCharEncodingHandlerPtr;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:31"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:31"]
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
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "1114:5"]
    pub const XML_PARSE_BIG_LINES: C2RustUnnamed = 4194304;
    #[c2rust::src_loc = "1113:5"]
    pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed = 2097152;
    #[c2rust::src_loc = "1112:5"]
    pub const XML_PARSE_OLDSAX: C2RustUnnamed = 1048576;
    #[c2rust::src_loc = "1111:5"]
    pub const XML_PARSE_HUGE: C2RustUnnamed = 524288;
    #[c2rust::src_loc = "1110:5"]
    pub const XML_PARSE_NOBASEFIX: C2RustUnnamed = 262144;
    #[c2rust::src_loc = "1109:5"]
    pub const XML_PARSE_OLD10: C2RustUnnamed = 131072;
    #[c2rust::src_loc = "1106:5"]
    pub const XML_PARSE_COMPACT: C2RustUnnamed = 65536;
    #[c2rust::src_loc = "1105:5"]
    pub const XML_PARSE_NOXINCNODE: C2RustUnnamed = 32768;
    #[c2rust::src_loc = "1104:5"]
    pub const XML_PARSE_NOCDATA: C2RustUnnamed = 16384;
    #[c2rust::src_loc = "1103:5"]
    pub const XML_PARSE_NSCLEAN: C2RustUnnamed = 8192;
    #[c2rust::src_loc = "1102:5"]
    pub const XML_PARSE_NODICT: C2RustUnnamed = 4096;
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed = 2048;
    #[c2rust::src_loc = "1100:5"]
    pub const XML_PARSE_XINCLUDE: C2RustUnnamed = 1024;
    #[c2rust::src_loc = "1099:5"]
    pub const XML_PARSE_SAX1: C2RustUnnamed = 512;
    #[c2rust::src_loc = "1098:5"]
    pub const XML_PARSE_NOBLANKS: C2RustUnnamed = 256;
    #[c2rust::src_loc = "1097:5"]
    pub const XML_PARSE_PEDANTIC: C2RustUnnamed = 128;
    #[c2rust::src_loc = "1096:5"]
    pub const XML_PARSE_NOWARNING: C2RustUnnamed = 64;
    #[c2rust::src_loc = "1095:5"]
    pub const XML_PARSE_NOERROR: C2RustUnnamed = 32;
    #[c2rust::src_loc = "1094:5"]
    pub const XML_PARSE_DTDVALID: C2RustUnnamed = 16;
    #[c2rust::src_loc = "1093:5"]
    pub const XML_PARSE_DTDATTR: C2RustUnnamed = 8;
    #[c2rust::src_loc = "1092:5"]
    pub const XML_PARSE_DTDLOAD: C2RustUnnamed = 4;
    #[c2rust::src_loc = "1091:5"]
    pub const XML_PARSE_NOENT: C2RustUnnamed = 2;
    #[c2rust::src_loc = "1090:5"]
    pub const XML_PARSE_RECOVER: C2RustUnnamed = 1;
    #[c2rust::src_loc = "139:9"]
    pub const XML_DETECT_IDS: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
    #[c2rust::src_loc = "148:9"]
    pub const XML_COMPLETE_ATTRS: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
    #[c2rust::src_loc = "671:9"]
    pub const XML_SAX2_MAGIC: std::ffi::c_uint = unsafe { 0xdeedbeaf as std::ffi::c_uint };
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInputBufferPtr, xmlParserInputPtr,
        xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "853:11"]
        pub fn xmlStopParser(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "982:11"]
        pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "1014:11"]
        pub fn xmlCreatePushParserCtxt(
            sax: xmlSAXHandlerPtr,
            user_data: *mut std::ffi::c_void,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            filename: *const std::ffi::c_char,
        ) -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "1020:11"]
        pub fn xmlParseChunk(
            ctxt: xmlParserCtxtPtr,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            terminate: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1077:11"]
        pub fn xmlByteConsumed(ctxt: xmlParserCtxtPtr) -> std::ffi::c_long;
        #[c2rust::src_loc = "1117:11"]
        pub fn xmlCtxtReset(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "1125:11"]
        pub fn xmlCtxtUseOptions(
            ctxt: xmlParserCtxtPtr,
            options: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:31"]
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
        #[c2rust::src_loc = "46:11"]
        pub fn xmlDictFree(dict: xmlDictPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlDictLookup(
            dict: xmlDictPtr,
            name: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlDictQLookup(
            dict: xmlDictPtr,
            prefix: *const xmlChar,
            name: *const xmlChar,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "64:11"]
        pub fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:31"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:31"]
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
        #[c2rust::src_loc = "172:11"]
        pub fn xmlHashLookup(table: xmlHashTablePtr, name: *const xmlChar)
            -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:31"]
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
    #[c2rust::src_loc = "141:1"]
    pub type xmlIDTable = _xmlHashTable;
    #[c2rust::src_loc = "142:1"]
    pub type xmlIDTablePtr = *mut xmlIDTable;
    #[c2rust::src_loc = "149:1"]
    pub type xmlRefTable = _xmlHashTable;
    #[c2rust::src_loc = "150:1"]
    pub type xmlRefTablePtr = *mut xmlRefTable;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{xmlAttr, xmlAttrPtr, xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "277:11"]
        pub fn xmlIsID(doc: xmlDocPtr, elem: xmlNodePtr, attr: xmlAttrPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "291:11"]
        pub fn xmlFreeRefTable(table: xmlRefTablePtr);
        #[c2rust::src_loc = "439:11"]
        pub fn xmlValidatePushElement(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            qname: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "444:11"]
        pub fn xmlValidatePushCData(
            ctxt: xmlValidCtxtPtr,
            data: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "448:11"]
        pub fn xmlValidatePopElement(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            qname: *const xmlChar,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:31"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:31"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:31"]
pub mod globals_h {
    #[c2rust::src_loc = "117:1"]
    pub type xmlDeregisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    use super::tree_h::xmlNodePtr;
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
        #[c2rust::src_loc = "479:11"]
        pub fn __xmlDeregisterNodeDefaultValue() -> *mut xmlDeregisterNodeFunc;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/relaxng.h:33"]
pub mod relaxng_h {
    #[c2rust::src_loc = "23:1"]
    pub type xmlRelaxNG = _xmlRelaxNG;
    #[c2rust::src_loc = "24:1"]
    pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
    #[c2rust::src_loc = "35:1"]
    pub type xmlRelaxNGValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "47:1"]
    pub type xmlRelaxNGValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "54:1"]
    pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "55:1"]
    pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "57:1"]
    pub type xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "58:1"]
    pub type xmlRelaxNGValidCtxtPtr = *mut xmlRelaxNGValidCtxt;
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    use super::xmlerror_h::xmlStructuredErrorFunc;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "23:16"]
        pub type _xmlRelaxNG;
        #[c2rust::src_loc = "54:16"]
        pub type _xmlRelaxNGParserCtxt;
        #[c2rust::src_loc = "57:16"]
        pub type _xmlRelaxNGValidCtxt;
        #[c2rust::src_loc = "127:11"]
        pub fn xmlRelaxNGNewParserCtxt(URL: *const std::ffi::c_char) -> xmlRelaxNGParserCtxtPtr;
        #[c2rust::src_loc = "139:11"]
        pub fn xmlRelaxNGFreeParserCtxt(ctxt: xmlRelaxNGParserCtxtPtr);
        #[c2rust::src_loc = "141:11"]
        pub fn xmlRelaxNGSetParserErrors(
            ctxt: xmlRelaxNGParserCtxtPtr,
            err: xmlRelaxNGValidityErrorFunc,
            warn: xmlRelaxNGValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "156:11"]
        pub fn xmlRelaxNGParse(ctxt: xmlRelaxNGParserCtxtPtr) -> xmlRelaxNGPtr;
        #[c2rust::src_loc = "158:11"]
        pub fn xmlRelaxNGFree(schema: xmlRelaxNGPtr);
        #[c2rust::src_loc = "171:11"]
        pub fn xmlRelaxNGSetValidErrors(
            ctxt: xmlRelaxNGValidCtxtPtr,
            err: xmlRelaxNGValidityErrorFunc,
            warn: xmlRelaxNGValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "181:11"]
        pub fn xmlRelaxNGSetValidStructuredErrors(
            ctxt: xmlRelaxNGValidCtxtPtr,
            serror: xmlStructuredErrorFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "184:11"]
        pub fn xmlRelaxNGNewValidCtxt(schema: xmlRelaxNGPtr) -> xmlRelaxNGValidCtxtPtr;
        #[c2rust::src_loc = "186:11"]
        pub fn xmlRelaxNGFreeValidCtxt(ctxt: xmlRelaxNGValidCtxtPtr);
        #[c2rust::src_loc = "194:11"]
        pub fn xmlRelaxNGValidatePushElement(
            ctxt: xmlRelaxNGValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "198:11"]
        pub fn xmlRelaxNGValidatePushCData(
            ctxt: xmlRelaxNGValidCtxtPtr,
            data: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "202:11"]
        pub fn xmlRelaxNGValidatePopElement(
            ctxt: xmlRelaxNGValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "206:11"]
        pub fn xmlRelaxNGValidateFullElement(
            ctxt: xmlRelaxNGValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemas.h:33"]
pub mod xmlschemas_h {
    #[c2rust::src_loc = "84:1"]
    pub type xmlSchema = _xmlSchema;
    #[c2rust::src_loc = "85:1"]
    pub type xmlSchemaPtr = *mut xmlSchema;
    #[c2rust::src_loc = "95:1"]
    pub type xmlSchemaValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "106:1"]
    pub type xmlSchemaValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "112:1"]
    pub type xmlSchemaParserCtxt = _xmlSchemaParserCtxt;
    #[c2rust::src_loc = "113:1"]
    pub type xmlSchemaParserCtxtPtr = *mut xmlSchemaParserCtxt;
    #[c2rust::src_loc = "115:1"]
    pub type xmlSchemaValidCtxt = _xmlSchemaValidCtxt;
    #[c2rust::src_loc = "116:1"]
    pub type xmlSchemaValidCtxtPtr = *mut xmlSchemaValidCtxt;
    #[c2rust::src_loc = "131:1"]
    pub type xmlSchemaValidityLocatorFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *mut *const std::ffi::c_char,
            *mut std::ffi::c_ulong,
        ) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "225:1"]
    pub type xmlSchemaSAXPlugStruct = _xmlSchemaSAXPlug;
    #[c2rust::src_loc = "226:1"]
    pub type xmlSchemaSAXPlugPtr = *mut xmlSchemaSAXPlugStruct;
    use super::tree_h::xmlSAXHandlerPtr;
    use super::xmlerror_h::xmlStructuredErrorFunc;
    extern "C" {
        #[c2rust::src_loc = "84:16"]
        pub type _xmlSchema;
        #[c2rust::src_loc = "112:16"]
        pub type _xmlSchemaParserCtxt;
        #[c2rust::src_loc = "115:16"]
        pub type _xmlSchemaValidCtxt;
        #[c2rust::src_loc = "225:16"]
        pub type _xmlSchemaSAXPlug;
        #[c2rust::src_loc = "137:11"]
        pub fn xmlSchemaNewParserCtxt(URL: *const std::ffi::c_char) -> xmlSchemaParserCtxtPtr;
        #[c2rust::src_loc = "144:11"]
        pub fn xmlSchemaFreeParserCtxt(ctxt: xmlSchemaParserCtxtPtr);
        #[c2rust::src_loc = "146:11"]
        pub fn xmlSchemaSetParserErrors(
            ctxt: xmlSchemaParserCtxtPtr,
            err: xmlSchemaValidityErrorFunc,
            warn: xmlSchemaValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "160:11"]
        pub fn xmlSchemaIsValid(ctxt: xmlSchemaValidCtxtPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "163:11"]
        pub fn xmlSchemaParse(ctxt: xmlSchemaParserCtxtPtr) -> xmlSchemaPtr;
        #[c2rust::src_loc = "165:11"]
        pub fn xmlSchemaFree(schema: xmlSchemaPtr);
        #[c2rust::src_loc = "175:11"]
        pub fn xmlSchemaSetValidErrors(
            ctxt: xmlSchemaValidCtxtPtr,
            err: xmlSchemaValidityErrorFunc,
            warn: xmlSchemaValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "180:11"]
        pub fn xmlSchemaSetValidStructuredErrors(
            ctxt: xmlSchemaValidCtxtPtr,
            serror: xmlStructuredErrorFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "198:11"]
        pub fn xmlSchemaNewValidCtxt(schema: xmlSchemaPtr) -> xmlSchemaValidCtxtPtr;
        #[c2rust::src_loc = "200:11"]
        pub fn xmlSchemaFreeValidCtxt(ctxt: xmlSchemaValidCtxtPtr);
        #[c2rust::src_loc = "228:11"]
        pub fn xmlSchemaSAXPlug(
            ctxt: xmlSchemaValidCtxtPtr,
            sax: *mut xmlSAXHandlerPtr,
            user_data: *mut *mut std::ffi::c_void,
        ) -> xmlSchemaSAXPlugPtr;
        #[c2rust::src_loc = "232:11"]
        pub fn xmlSchemaSAXUnplug(plug: xmlSchemaSAXPlugPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "236:11"]
        pub fn xmlSchemaValidateSetLocator(
            vctxt: xmlSchemaValidCtxtPtr,
            f: xmlSchemaValidityLocatorFunc,
            ctxt: *mut std::ffi::c_void,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlreader.h:33"]
pub mod xmlreader_h {
    #[c2rust::src_loc = "31:9"]
    pub type xmlParserSeverities = std::ffi::c_uint;
    #[c2rust::src_loc = "35:5"]
    pub const XML_PARSER_SEVERITY_ERROR: xmlParserSeverities = 4;
    #[c2rust::src_loc = "34:5"]
    pub const XML_PARSER_SEVERITY_WARNING: xmlParserSeverities = 3;
    #[c2rust::src_loc = "33:5"]
    pub const XML_PARSER_SEVERITY_VALIDITY_ERROR: xmlParserSeverities = 2;
    #[c2rust::src_loc = "32:5"]
    pub const XML_PARSER_SEVERITY_VALIDITY_WARNING: xmlParserSeverities = 1;
    #[c2rust::src_loc = "45:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "51:5"]
    pub const XML_TEXTREADER_MODE_READING: C2RustUnnamed_0 = 5;
    #[c2rust::src_loc = "50:5"]
    pub const XML_TEXTREADER_MODE_CLOSED: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "49:5"]
    pub const XML_TEXTREADER_MODE_EOF: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "48:5"]
    pub const XML_TEXTREADER_MODE_ERROR: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "47:5"]
    pub const XML_TEXTREADER_MODE_INTERACTIVE: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "46:5"]
    pub const XML_TEXTREADER_MODE_INITIAL: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "61:9"]
    pub type xmlParserProperties = std::ffi::c_uint;
    #[c2rust::src_loc = "65:5"]
    pub const XML_PARSER_SUBST_ENTITIES: xmlParserProperties = 4;
    #[c2rust::src_loc = "64:5"]
    pub const XML_PARSER_VALIDATE: xmlParserProperties = 3;
    #[c2rust::src_loc = "63:5"]
    pub const XML_PARSER_DEFAULTATTRS: xmlParserProperties = 2;
    #[c2rust::src_loc = "62:5"]
    pub const XML_PARSER_LOADDTD: xmlParserProperties = 1;
    #[c2rust::src_loc = "73:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "91:5"]
    pub const XML_READER_TYPE_XML_DECLARATION: C2RustUnnamed_1 = 17;
    #[c2rust::src_loc = "90:5"]
    pub const XML_READER_TYPE_END_ENTITY: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "89:5"]
    pub const XML_READER_TYPE_END_ELEMENT: C2RustUnnamed_1 = 15;
    #[c2rust::src_loc = "88:5"]
    pub const XML_READER_TYPE_SIGNIFICANT_WHITESPACE: C2RustUnnamed_1 = 14;
    #[c2rust::src_loc = "87:5"]
    pub const XML_READER_TYPE_WHITESPACE: C2RustUnnamed_1 = 13;
    #[c2rust::src_loc = "86:5"]
    pub const XML_READER_TYPE_NOTATION: C2RustUnnamed_1 = 12;
    #[c2rust::src_loc = "85:5"]
    pub const XML_READER_TYPE_DOCUMENT_FRAGMENT: C2RustUnnamed_1 = 11;
    #[c2rust::src_loc = "84:5"]
    pub const XML_READER_TYPE_DOCUMENT_TYPE: C2RustUnnamed_1 = 10;
    #[c2rust::src_loc = "83:5"]
    pub const XML_READER_TYPE_DOCUMENT: C2RustUnnamed_1 = 9;
    #[c2rust::src_loc = "82:5"]
    pub const XML_READER_TYPE_COMMENT: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "81:5"]
    pub const XML_READER_TYPE_PROCESSING_INSTRUCTION: C2RustUnnamed_1 = 7;
    #[c2rust::src_loc = "80:5"]
    pub const XML_READER_TYPE_ENTITY: C2RustUnnamed_1 = 6;
    #[c2rust::src_loc = "79:5"]
    pub const XML_READER_TYPE_ENTITY_REFERENCE: C2RustUnnamed_1 = 5;
    #[c2rust::src_loc = "78:5"]
    pub const XML_READER_TYPE_CDATA: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "77:5"]
    pub const XML_READER_TYPE_TEXT: C2RustUnnamed_1 = 3;
    #[c2rust::src_loc = "76:5"]
    pub const XML_READER_TYPE_ATTRIBUTE: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "75:5"]
    pub const XML_READER_TYPE_ELEMENT: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "74:5"]
    pub const XML_READER_TYPE_NONE: C2RustUnnamed_1 = 0;
    #[c2rust::src_loc = "400:1"]
    pub type xmlTextReaderErrorFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const std::ffi::c_char,
            xmlParserSeverities,
            xmlTextReaderLocatorPtr,
        ) -> (),
    >;
    #[c2rust::src_loc = "389:1"]
    pub type xmlTextReaderLocatorPtr = *mut std::ffi::c_void;
    #[c2rust::src_loc = "99:1"]
    pub type xmlTextReader = _xmlTextReader;
    #[c2rust::src_loc = "106:1"]
    pub type xmlTextReaderPtr = *mut xmlTextReader;
    use super::_xmlTextReader;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/pattern.h:44"]
pub mod pattern_h {
    #[c2rust::src_loc = "30:1"]
    pub type xmlPatternPtr = *mut xmlPattern;
    #[c2rust::src_loc = "29:1"]
    pub type xmlPattern = _xmlPattern;
    use super::dict_h::xmlDict;
    use super::tree_h::{xmlNode, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "29:16"]
        pub type _xmlPattern;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlFreePattern(comp: xmlPatternPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlPatterncompile(
            pattern: *const xmlChar,
            dict: *mut xmlDict,
            flags: std::ffi::c_int,
            namespaces: *mut *const xmlChar,
        ) -> xmlPatternPtr;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlPatternMatch(comp: xmlPatternPtr, node: xmlNodePtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xinclude.h:41"]
pub mod xinclude_h {
    #[c2rust::src_loc = "87:1"]
    pub type xmlXIncludeCtxtPtr = *mut xmlXIncludeCtxt;
    #[c2rust::src_loc = "86:1"]
    pub type xmlXIncludeCtxt = _xmlXIncludeCtxt;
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
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    extern "C" {
        #[c2rust::src_loc = "86:16"]
        pub type _xmlXIncludeCtxt;
        #[c2rust::src_loc = "113:11"]
        pub fn xmlXIncludeNewContext(doc: xmlDocPtr) -> xmlXIncludeCtxtPtr;
        #[c2rust::src_loc = "115:11"]
        pub fn xmlXIncludeSetFlags(
            ctxt: xmlXIncludeCtxtPtr,
            flags: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "118:11"]
        pub fn xmlXIncludeFreeContext(ctxt: xmlXIncludeCtxtPtr);
        #[c2rust::src_loc = "120:11"]
        pub fn xmlXIncludeProcessNode(
            ctxt: xmlXIncludeCtxtPtr,
            tree: xmlNodePtr,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:18"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:18"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "87:12"]
        pub static mut __xmlRegisterCallbacks: std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/SAX2.h:31"]
pub mod SAX2_h {
    use super::tree_h::xmlSAXHandler;
    extern "C" {
        #[c2rust::src_loc = "155:11"]
        pub fn xmlSAXVersion(hdlr: *mut xmlSAXHandler, version: std::ffi::c_int)
            -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:34"]
pub mod parserInternals_h {
    use super::encoding_h::{xmlCharEncodingHandler, xmlCharEncodingHandlerPtr};
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr};
    extern "C" {
        #[c2rust::src_loc = "339:11"]
        pub fn xmlSwitchToEncoding(
            ctxt: xmlParserCtxtPtr,
            handler: xmlCharEncodingHandlerPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "376:11"]
        pub fn xmlNewInputStream(ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr;
        #[c2rust::src_loc = "543:11"]
        pub fn inputPush(ctxt: xmlParserCtxtPtr, value: xmlParserInputPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:39"]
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
    use super::tree_h::{
        xmlBuf, xmlBufPtr, xmlBufferAllocationScheme, xmlParserInput, xmlParserInputPtr,
        XML_BUFFER_ALLOC_DOUBLEIT,
    };
    extern "C" {
        #[c2rust::src_loc = "23:1"]
        pub fn xmlBufCreateSize(size: size_t) -> xmlBufPtr;
        #[c2rust::src_loc = "26:1"]
        pub fn xmlBufSetAllocationScheme(
            buf: xmlBufPtr,
            scheme: xmlBufferAllocationScheme,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "28:1"]
        pub fn xmlBufGetAllocationScheme(buf: xmlBufPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "30:1"]
        pub fn xmlBufFree(buf: xmlBufPtr);
        #[c2rust::src_loc = "31:1"]
        pub fn xmlBufEmpty(buf: xmlBufPtr);
        #[c2rust::src_loc = "64:1"]
        pub fn xmlBufResetInput(buf: xmlBufPtr, input: xmlParserInputPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:28"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stdarg_va_list_h::va_list;
pub use self::__stddef_size_t_h::size_t;
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictCreate, xmlDictFree, xmlDictLookup, xmlDictOwns, xmlDictPtr,
    xmlDictQLookup,
};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, xmlFindCharEncodingHandler,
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
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::globals_h::{
    __xmlDeregisterNodeDefaultValue, __xmlGenericError, __xmlGenericErrorContext,
    xmlDeregisterNodeFunc, xmlFree, xmlMalloc, xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashDeallocator, xmlHashFree, xmlHashLookup, xmlHashTable, xmlHashTablePtr,
};
pub use self::iconv_h::iconv_t;
pub use self::internal::{__builtin_va_list, __va_list_tag};
use self::libxml_h::__xmlRegisterCallbacks;
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlByteConsumed, xmlCreatePushParserCtxt,
    xmlCtxtReset, xmlCtxtUseOptions, xmlFreeParserCtxt, xmlParseChunk, xmlParserInputDeallocate,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, xmlStopParser,
    C2RustUnnamed, XML_COMPLETE_ATTRS, XML_DETECT_IDS, XML_PARSER_ATTRIBUTE_VALUE,
    XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT, XML_PARSER_DTD,
    XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF,
    XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI, XML_PARSER_PROLOG,
    XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL,
    XML_PARSE_BIG_LINES, XML_PARSE_COMPACT, XML_PARSE_DOM, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD,
    XML_PARSE_DTDVALID, XML_PARSE_HUGE, XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX,
    XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA, XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR,
    XML_PARSE_NONET, XML_PARSE_NOWARNING, XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10,
    XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER,
    XML_PARSE_RECOVER, XML_PARSE_SAX, XML_PARSE_SAX1, XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE,
    XML_SAX2_MAGIC,
};
pub use self::pattern_h::{
    _xmlPattern, xmlFreePattern, xmlPattern, xmlPatternMatch, xmlPatternPtr, xmlPatterncompile,
};
pub use self::relaxng_h::{
    _xmlRelaxNG, _xmlRelaxNGParserCtxt, _xmlRelaxNGValidCtxt, xmlRelaxNG, xmlRelaxNGFree,
    xmlRelaxNGFreeParserCtxt, xmlRelaxNGFreeValidCtxt, xmlRelaxNGNewParserCtxt,
    xmlRelaxNGNewValidCtxt, xmlRelaxNGParse, xmlRelaxNGParserCtxt, xmlRelaxNGParserCtxtPtr,
    xmlRelaxNGPtr, xmlRelaxNGSetParserErrors, xmlRelaxNGSetValidErrors,
    xmlRelaxNGSetValidStructuredErrors, xmlRelaxNGValidCtxt, xmlRelaxNGValidCtxtPtr,
    xmlRelaxNGValidateFullElement, xmlRelaxNGValidatePopElement, xmlRelaxNGValidatePushCData,
    xmlRelaxNGValidatePushElement, xmlRelaxNGValidityErrorFunc, xmlRelaxNGValidityWarningFunc,
};
use self::stdio_h::vsnprintf;
use self::string_h::memset;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlBuffer, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlID,
    _xmlNode, _xmlNs, xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufContent,
    xmlBufGetNodeContent, xmlBufPtr, xmlBufShrink, xmlBufUse, xmlBuffer, xmlBufferAllocationScheme,
    xmlBufferCat, xmlBufferCreate, xmlBufferFree, xmlBufferPtr, xmlCopyDtd, xmlDoc, xmlDocCopyNode,
    xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent, xmlElementContentOccur, xmlElementContentPtr,
    xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr, xmlEnumeration,
    xmlEnumerationPtr, xmlFreeDoc, xmlFreeDtd, xmlFreeNode, xmlFreeNs, xmlFreeNsList, xmlGetLineNo,
    xmlGetNoNsProp, xmlGetNsProp, xmlID, xmlIDPtr, xmlIsBlankNode, xmlNewDocText, xmlNode,
    xmlNodeDump, xmlNodeGetBase, xmlNodeGetLang, xmlNodeGetSpacePreserve, xmlNodeListGetString,
    xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput,
    xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXHandler,
    xmlSAXHandlerPtr, xmlSAXLocator, xmlSAXLocatorPtr, xmlSearchNs, xmlSplitQName2, xmlUnlinkNode,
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
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlFreeRefTable, xmlIDTable, xmlIDTablePtr, xmlIsID,
    xmlRefTable, xmlRefTablePtr, xmlValidCtxt, xmlValidCtxtPtr, xmlValidState,
    xmlValidatePopElement, xmlValidatePushCData, xmlValidatePushElement, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xinclude_h::{
    _xmlXIncludeCtxt, xmlXIncludeCtxt, xmlXIncludeCtxtPtr, xmlXIncludeFreeContext,
    xmlXIncludeNewContext, xmlXIncludeProcessNode, xmlXIncludeSetFlags, XINCLUDE_NODE, XINCLUDE_NS,
    XINCLUDE_OLD_NS,
};
pub use self::xmlIO_h::{
    _xmlParserInputBuffer, xmlAllocParserInputBuffer, xmlFreeParserInputBuffer,
    xmlInputCloseCallback, xmlInputReadCallback, xmlParserGetDirectory,
    xmlParserInputBufferCreateFd, xmlParserInputBufferCreateFilename, xmlParserInputBufferCreateIO,
    xmlParserInputBufferCreateStatic, xmlParserInputBufferRead,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlParserError,
    xmlParserValidityError, xmlParserValidityWarning, xmlParserWarning, xmlStructuredErrorFunc,
    XML_ERR_ERROR, XML_ERR_FATAL, XML_ERR_NONE, XML_ERR_WARNING,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlreader_h::{
    xmlParserProperties, xmlParserSeverities, xmlTextReader, xmlTextReaderErrorFunc,
    xmlTextReaderLocatorPtr, xmlTextReaderPtr, C2RustUnnamed_0, C2RustUnnamed_1,
    XML_PARSER_DEFAULTATTRS, XML_PARSER_LOADDTD, XML_PARSER_SEVERITY_ERROR,
    XML_PARSER_SEVERITY_VALIDITY_ERROR, XML_PARSER_SEVERITY_VALIDITY_WARNING,
    XML_PARSER_SEVERITY_WARNING, XML_PARSER_SUBST_ENTITIES, XML_PARSER_VALIDATE,
    XML_READER_TYPE_ATTRIBUTE, XML_READER_TYPE_CDATA, XML_READER_TYPE_COMMENT,
    XML_READER_TYPE_DOCUMENT, XML_READER_TYPE_DOCUMENT_FRAGMENT, XML_READER_TYPE_DOCUMENT_TYPE,
    XML_READER_TYPE_ELEMENT, XML_READER_TYPE_END_ELEMENT, XML_READER_TYPE_END_ENTITY,
    XML_READER_TYPE_ENTITY, XML_READER_TYPE_ENTITY_REFERENCE, XML_READER_TYPE_NONE,
    XML_READER_TYPE_NOTATION, XML_READER_TYPE_PROCESSING_INSTRUCTION,
    XML_READER_TYPE_SIGNIFICANT_WHITESPACE, XML_READER_TYPE_TEXT, XML_READER_TYPE_WHITESPACE,
    XML_READER_TYPE_XML_DECLARATION, XML_TEXTREADER_MODE_CLOSED, XML_TEXTREADER_MODE_EOF,
    XML_TEXTREADER_MODE_ERROR, XML_TEXTREADER_MODE_INITIAL, XML_TEXTREADER_MODE_INTERACTIVE,
    XML_TEXTREADER_MODE_READING,
};
pub use self::xmlschemas_h::{
    _xmlSchema, _xmlSchemaParserCtxt, _xmlSchemaSAXPlug, _xmlSchemaValidCtxt, xmlSchema,
    xmlSchemaFree, xmlSchemaFreeParserCtxt, xmlSchemaFreeValidCtxt, xmlSchemaIsValid,
    xmlSchemaNewParserCtxt, xmlSchemaNewValidCtxt, xmlSchemaParse, xmlSchemaParserCtxt,
    xmlSchemaParserCtxtPtr, xmlSchemaPtr, xmlSchemaSAXPlug, xmlSchemaSAXPlugPtr,
    xmlSchemaSAXPlugStruct, xmlSchemaSAXUnplug, xmlSchemaSetParserErrors, xmlSchemaSetValidErrors,
    xmlSchemaSetValidStructuredErrors, xmlSchemaValidCtxt, xmlSchemaValidCtxtPtr,
    xmlSchemaValidateSetLocator, xmlSchemaValidityErrorFunc, xmlSchemaValidityLocatorFunc,
    xmlSchemaValidityWarningFunc,
};
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrcat, xmlStrdup, xmlStrlen};
use self::SAX2_h::xmlSAXVersion;
pub use self::__stddef_null_h::NULL;
use self::buf_h::{
    xmlBufCreateSize, xmlBufEmpty, xmlBufFree, xmlBufGetAllocationScheme, xmlBufResetInput,
    xmlBufSetAllocationScheme,
};
use self::parserInternals_h::{inputPush, xmlNewInputStream, xmlSwitchToEncoding};
use self::uri_h::xmlCanonicPath;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "122:8"]
pub struct _xmlTextReader {
    pub mode: std::ffi::c_int,
    pub doc: xmlDocPtr,
    pub validate: xmlTextReaderValidate,
    pub allocs: std::ffi::c_int,
    pub state: xmlTextReaderState,
    pub ctxt: xmlParserCtxtPtr,
    pub sax: xmlSAXHandlerPtr,
    pub input: xmlParserInputBufferPtr,
    pub startElement: startElementSAXFunc,
    pub endElement: endElementSAXFunc,
    pub startElementNs: startElementNsSAX2Func,
    pub endElementNs: endElementNsSAX2Func,
    pub characters: charactersSAXFunc,
    pub cdataBlock: cdataBlockSAXFunc,
    pub base: std::ffi::c_uint,
    pub cur: std::ffi::c_uint,
    pub node: xmlNodePtr,
    pub curnode: xmlNodePtr,
    pub depth: std::ffi::c_int,
    pub faketext: xmlNodePtr,
    pub preserve: std::ffi::c_int,
    pub buffer: xmlBufPtr,
    pub dict: xmlDictPtr,
    pub ent: xmlNodePtr,
    pub entNr: std::ffi::c_int,
    pub entMax: std::ffi::c_int,
    pub entTab: *mut xmlNodePtr,
    pub errorFunc: xmlTextReaderErrorFunc,
    pub errorFuncArg: *mut std::ffi::c_void,
    pub rngSchemas: xmlRelaxNGPtr,
    pub rngValidCtxt: xmlRelaxNGValidCtxtPtr,
    pub rngPreserveCtxt: std::ffi::c_int,
    pub rngValidErrors: std::ffi::c_int,
    pub rngFullNode: xmlNodePtr,
    pub xsdSchemas: xmlSchemaPtr,
    pub xsdValidCtxt: xmlSchemaValidCtxtPtr,
    pub xsdPreserveCtxt: std::ffi::c_int,
    pub xsdValidErrors: std::ffi::c_int,
    pub xsdPlug: xmlSchemaSAXPlugPtr,
    pub xinclude: std::ffi::c_int,
    pub xinclude_name: *const xmlChar,
    pub xincctxt: xmlXIncludeCtxtPtr,
    pub in_xinclude: std::ffi::c_int,
    pub patternNr: std::ffi::c_int,
    pub patternMax: std::ffi::c_int,
    pub patternTab: *mut xmlPatternPtr,
    pub preserves: std::ffi::c_int,
    pub parserFlags: std::ffi::c_int,
    pub sErrorFunc: xmlStructuredErrorFunc,
}
#[c2rust::src_loc = "104:9"]
pub type xmlTextReaderState = std::ffi::c_int;
#[c2rust::src_loc = "112:5"]
pub const XML_TEXTREADER_ERROR: xmlTextReaderState = 6;
#[c2rust::src_loc = "111:5"]
pub const XML_TEXTREADER_DONE: xmlTextReaderState = 5;
#[c2rust::src_loc = "110:5"]
pub const XML_TEXTREADER_BACKTRACK: xmlTextReaderState = 4;
#[c2rust::src_loc = "109:5"]
pub const XML_TEXTREADER_EMPTY: xmlTextReaderState = 3;
#[c2rust::src_loc = "108:5"]
pub const XML_TEXTREADER_END: xmlTextReaderState = 2;
#[c2rust::src_loc = "107:5"]
pub const XML_TEXTREADER_ELEMENT: xmlTextReaderState = 1;
#[c2rust::src_loc = "106:5"]
pub const XML_TEXTREADER_START: xmlTextReaderState = 0;
#[c2rust::src_loc = "105:5"]
pub const XML_TEXTREADER_NONE: xmlTextReaderState = -1;
#[c2rust::src_loc = "115:9"]
pub type xmlTextReaderValidate = std::ffi::c_uint;
#[c2rust::src_loc = "119:5"]
pub const XML_TEXTREADER_VALIDATE_XSD: xmlTextReaderValidate = 4;
#[c2rust::src_loc = "118:5"]
pub const XML_TEXTREADER_VALIDATE_RNG: xmlTextReaderValidate = 2;
#[c2rust::src_loc = "117:5"]
pub const XML_TEXTREADER_VALIDATE_DTD: xmlTextReaderValidate = 1;
#[c2rust::src_loc = "116:5"]
pub const XML_TEXTREADER_NOT_VALIDATE: xmlTextReaderValidate = 0;
#[c2rust::src_loc = "49:9"]
pub const MAX_ERR_MSG_SIZE: std::ffi::c_int = unsafe { 64000 as std::ffi::c_int };
#[c2rust::src_loc = "93:9"]
pub const CHUNK_SIZE: std::ffi::c_int = unsafe { 512 as std::ffi::c_int };
#[c2rust::src_loc = "101:9"]
pub const XML_TEXTREADER_INPUT: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "102:9"]
pub const XML_TEXTREADER_CTXT: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
#[c2rust::src_loc = "189:9"]
pub const NODE_IS_EMPTY: std::ffi::c_int = unsafe { 0x1 as std::ffi::c_int };
#[c2rust::src_loc = "190:9"]
pub const NODE_IS_PRESERVED: std::ffi::c_int = unsafe { 0x2 as std::ffi::c_int };
#[c2rust::src_loc = "191:9"]
pub const NODE_IS_SPRESERVED: std::ffi::c_int = unsafe { 0x4 as std::ffi::c_int };
#[c2rust::src_loc = "230:1"]
unsafe extern "C" fn xmlFreeID(mut id: xmlIDPtr) {
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if id.is_null() {
        return;
    }
    if !((*id).doc).is_null() {
        dict = (*(*id).doc).dict as xmlDictPtr;
    }
    if !((*id).value).is_null() {
        if !((*id).value).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*id).value) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*id).value as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if !((*id).name).is_null() {
        if !((*id).name).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*id).name) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*id).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    xmlFree.expect("non-null function pointer")(id as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "255:1"]
unsafe extern "C" fn xmlTextReaderRemoveID(
    mut doc: xmlDocPtr,
    mut attr: xmlAttrPtr,
) -> std::ffi::c_int {
    let mut table: xmlIDTablePtr = 0 as *mut xmlIDTable;
    let mut id: xmlIDPtr = 0 as *mut xmlID;
    let mut ID: *mut xmlChar = 0 as *mut xmlChar;
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if attr.is_null() {
        return -(1 as std::ffi::c_int);
    }
    table = (*doc).ids as xmlIDTablePtr;
    if table.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ID = xmlNodeListGetString(doc, (*attr).children, 1 as std::ffi::c_int);
    if ID.is_null() {
        return -(1 as std::ffi::c_int);
    }
    id = xmlHashLookup(table as xmlHashTablePtr, ID) as xmlIDPtr;
    xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
    if id.is_null() || (*id).attr != attr {
        return -(1 as std::ffi::c_int);
    }
    (*id).name = (*attr).name;
    (*attr).name = NULL as *const xmlChar;
    (*id).attr = NULL as xmlAttrPtr;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "288:1"]
unsafe extern "C" fn xmlTextReaderFreeProp(mut reader: xmlTextReaderPtr, mut cur: xmlAttrPtr) {
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if !reader.is_null() && !((*reader).ctxt).is_null() {
        dict = (*(*reader).ctxt).dict;
    } else {
        dict = NULL as xmlDictPtr;
    }
    if cur.is_null() {
        return;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    if !((*cur).parent).is_null()
        && !((*(*cur).parent).doc).is_null()
        && (!((*(*(*cur).parent).doc).intSubset).is_null()
            || !((*(*(*cur).parent).doc).extSubset).is_null())
    {
        if xmlIsID(
            (*(*cur).parent).doc as xmlDocPtr,
            (*cur).parent as xmlNodePtr,
            cur,
        ) != 0
        {
            xmlTextReaderRemoveID((*(*cur).parent).doc as xmlDocPtr, cur);
        }
    }
    if !((*cur).children).is_null() {
        xmlTextReaderFreeNodeList(reader, (*cur).children as xmlNodePtr);
    }
    if !((*cur).name).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !reader.is_null()
        && !((*reader).ctxt).is_null()
        && (*(*reader).ctxt).freeAttrsNr < 100 as std::ffi::c_int
    {
        (*cur).next = (*(*reader).ctxt).freeAttrs as *mut _xmlAttr;
        (*(*reader).ctxt).freeAttrs = cur;
        (*(*reader).ctxt).freeAttrsNr += 1;
    } else {
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
    };
}
#[c2rust::src_loc = "329:1"]
unsafe extern "C" fn xmlTextReaderFreePropList(mut reader: xmlTextReaderPtr, mut cur: xmlAttrPtr) {
    let mut next: xmlAttrPtr = 0 as *mut xmlAttr;
    while !cur.is_null() {
        next = (*cur).next as xmlAttrPtr;
        xmlTextReaderFreeProp(reader, cur);
        cur = next;
    }
}
#[c2rust::src_loc = "348:1"]
unsafe extern "C" fn xmlTextReaderFreeNodeList(mut reader: xmlTextReaderPtr, mut cur: xmlNodePtr) {
    let mut next: xmlNodePtr = 0 as *mut xmlNode;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if !reader.is_null() && !((*reader).ctxt).is_null() {
        dict = (*(*reader).ctxt).dict;
    } else {
        dict = NULL as xmlDictPtr;
    }
    if cur.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeNsList(cur as xmlNsPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeDoc(cur as xmlDocPtr);
        return;
    }
    while !cur.is_null() {
        next = (*cur).next as xmlNodePtr;
        if (*cur).type_0 as std::ffi::c_uint != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !((*cur).children).is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if (*(*cur).children).parent == cur {
                    xmlTextReaderFreeNodeList(reader, (*cur).children as xmlNodePtr);
                }
                (*cur).children = NULL as *mut _xmlNode;
            }
            if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
                (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur);
            }
            if ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
                && !((*cur).properties).is_null()
            {
                xmlTextReaderFreePropList(reader, (*cur).properties as xmlAttrPtr);
            }
            if (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).content).is_null()
                    && (dict.is_null()
                        || xmlDictOwns(dict, (*cur).content as *const xmlChar)
                            == 0 as std::ffi::c_int)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).content as *mut std::ffi::c_char as *mut std::ffi::c_void,
                    );
                }
            }
            if ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
                && !((*cur).nsDef).is_null()
            {
                xmlFreeNsList((*cur).nsDef as xmlNsPtr);
            }
            if (*cur).type_0 as std::ffi::c_uint
                != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).name).is_null()
                    && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
                    );
                }
            }
            if ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint)
                && !reader.is_null()
                && !((*reader).ctxt).is_null()
                && (*(*reader).ctxt).freeElemsNr < 100 as std::ffi::c_int
            {
                (*cur).next = (*(*reader).ctxt).freeElems as *mut _xmlNode;
                (*(*reader).ctxt).freeElems = cur;
                (*(*reader).ctxt).freeElemsNr += 1;
            } else {
                xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
            }
        }
        cur = next;
    }
}
#[c2rust::src_loc = "429:1"]
unsafe extern "C" fn xmlTextReaderFreeNode(mut reader: xmlTextReaderPtr, mut cur: xmlNodePtr) {
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if !reader.is_null() && !((*reader).ctxt).is_null() {
        dict = (*(*reader).ctxt).dict;
    } else {
        dict = NULL as xmlDictPtr;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        xmlFreeDtd(cur as xmlDtdPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeNs(cur as xmlNsPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlTextReaderFreeProp(reader, cur as xmlAttrPtr);
        return;
    }
    if !((*cur).children).is_null()
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*(*cur).children).parent == cur {
            xmlTextReaderFreeNodeList(reader, (*cur).children as xmlNodePtr);
        }
        (*cur).children = NULL as *mut _xmlNode;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
        && !((*cur).properties).is_null()
    {
        xmlTextReaderFreePropList(reader, (*cur).properties as xmlAttrPtr);
    }
    if (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*cur).content).is_null()
            && (dict.is_null()
                || xmlDictOwns(dict, (*cur).content as *const xmlChar) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*cur).content as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
        && !((*cur).nsDef).is_null()
    {
        xmlFreeNsList((*cur).nsDef as xmlNsPtr);
    }
    if (*cur).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*cur).name).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint)
        && !reader.is_null()
        && !((*reader).ctxt).is_null()
        && (*(*reader).ctxt).freeElemsNr < 100 as std::ffi::c_int
    {
        (*cur).next = (*(*reader).ctxt).freeElems as *mut _xmlNode;
        (*(*reader).ctxt).freeElems = cur;
        (*(*reader).ctxt).freeElemsNr += 1;
    } else {
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
    };
}
#[c2rust::src_loc = "497:1"]
unsafe extern "C" fn xmlTextReaderFreeIDTableEntry(
    mut id: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlFreeID(id as xmlIDPtr);
}
#[c2rust::src_loc = "508:1"]
unsafe extern "C" fn xmlTextReaderFreeIDTable(mut table: xmlIDTablePtr) {
    xmlHashFree(
        table as xmlHashTablePtr,
        Some(
            xmlTextReaderFreeIDTableEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[c2rust::src_loc = "520:1"]
unsafe extern "C" fn xmlTextReaderFreeDoc(mut reader: xmlTextReaderPtr, mut cur: xmlDocPtr) {
    let mut extSubset: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut intSubset: xmlDtdPtr = 0 as *mut xmlDtd;
    if cur.is_null() {
        return;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    if !((*cur).ids).is_null() {
        xmlTextReaderFreeIDTable((*cur).ids as xmlIDTablePtr);
    }
    (*cur).ids = NULL as *mut std::ffi::c_void;
    if !((*cur).refs).is_null() {
        xmlFreeRefTable((*cur).refs as xmlRefTablePtr);
    }
    (*cur).refs = NULL as *mut std::ffi::c_void;
    extSubset = (*cur).extSubset as xmlDtdPtr;
    intSubset = (*cur).intSubset as xmlDtdPtr;
    if intSubset == extSubset {
        extSubset = NULL as xmlDtdPtr;
    }
    if !extSubset.is_null() {
        xmlUnlinkNode((*cur).extSubset as xmlNodePtr);
        (*cur).extSubset = NULL as *mut _xmlDtd;
        xmlFreeDtd(extSubset);
    }
    if !intSubset.is_null() {
        xmlUnlinkNode((*cur).intSubset as xmlNodePtr);
        (*cur).intSubset = NULL as *mut _xmlDtd;
        xmlFreeDtd(intSubset);
    }
    if !((*cur).children).is_null() {
        xmlTextReaderFreeNodeList(reader, (*cur).children as xmlNodePtr);
    }
    if !((*cur).version).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).version as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).name).is_null() {
        xmlFree.expect("non-null function pointer")((*cur).name as *mut std::ffi::c_void);
    }
    if !((*cur).encoding).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).encoding as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).oldNs).is_null() {
        xmlFreeNsList((*cur).oldNs as xmlNsPtr);
    }
    if !((*cur).URL).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).URL as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).dict).is_null() {
        xmlDictFree((*cur).dict as xmlDictPtr);
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "605:1"]
unsafe extern "C" fn xmlTextReaderEntPush(
    mut reader: xmlTextReaderPtr,
    mut value: xmlNodePtr,
) -> std::ffi::c_int {
    if (*reader).entMax <= 0 as std::ffi::c_int {
        (*reader).entMax = 10 as std::ffi::c_int;
        (*reader).entTab = xmlMalloc.expect("non-null function pointer")(
            ((*reader).entMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*reader).entTab).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlMalloc failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    if (*reader).entNr >= (*reader).entMax {
        (*reader).entMax *= 2 as std::ffi::c_int;
        (*reader).entTab = xmlRealloc.expect("non-null function pointer")(
            (*reader).entTab as *mut std::ffi::c_void,
            ((*reader).entMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*reader).entTab).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlRealloc failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    let ref mut fresh0 = *((*reader).entTab).offset((*reader).entNr as isize);
    *fresh0 = value;
    (*reader).ent = value;
    let fresh1 = (*reader).entNr;
    (*reader).entNr = (*reader).entNr + 1;
    return fresh1;
}
#[c2rust::src_loc = "641:1"]
unsafe extern "C" fn xmlTextReaderEntPop(mut reader: xmlTextReaderPtr) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if (*reader).entNr <= 0 as std::ffi::c_int {
        return 0 as xmlNodePtr;
    }
    (*reader).entNr -= 1;
    if (*reader).entNr > 0 as std::ffi::c_int {
        (*reader).ent =
            *((*reader).entTab).offset(((*reader).entNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*reader).ent = NULL as xmlNodePtr;
    }
    ret = *((*reader).entTab).offset((*reader).entNr as isize);
    let ref mut fresh2 = *((*reader).entTab).offset((*reader).entNr as isize);
    *fresh2 = NULL as xmlNodePtr;
    return ret;
}
#[c2rust::src_loc = "666:1"]
unsafe extern "C" fn xmlTextReaderStartElement(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).startElement).is_some() {
        ((*reader).startElement).expect("non-null function pointer")(ctx, fullname, atts);
        if !((*ctxt).node).is_null()
            && !((*ctxt).input).is_null()
            && !((*(*ctxt).input).cur).is_null()
            && *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == '/' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '>' as i32
        {
            (*(*ctxt).node).extra = NODE_IS_EMPTY as std::ffi::c_ushort;
        }
    }
    if !reader.is_null() {
        (*reader).state = XML_TEXTREADER_ELEMENT;
    }
}
#[c2rust::src_loc = "693:1"]
unsafe extern "C" fn xmlTextReaderEndElement(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).endElement).is_some() {
        ((*reader).endElement).expect("non-null function pointer")(ctx, fullname);
    }
}
#[c2rust::src_loc = "721:1"]
unsafe extern "C" fn xmlTextReaderStartElementNs(
    mut ctx: *mut std::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut nb_namespaces: std::ffi::c_int,
    mut namespaces: *mut *const xmlChar,
    mut nb_attributes: std::ffi::c_int,
    mut nb_defaulted: std::ffi::c_int,
    mut attributes: *mut *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).startElementNs).is_some() {
        ((*reader).startElementNs).expect("non-null function pointer")(
            ctx,
            localname,
            prefix,
            URI,
            nb_namespaces,
            namespaces,
            nb_attributes,
            nb_defaulted,
            attributes,
        );
        if !((*ctxt).node).is_null()
            && !((*ctxt).input).is_null()
            && !((*(*ctxt).input).cur).is_null()
            && *((*(*ctxt).input).cur).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == '/' as i32
            && *((*(*ctxt).input).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == '>' as i32
        {
            (*(*ctxt).node).extra = NODE_IS_EMPTY as std::ffi::c_ushort;
        }
    }
    if !reader.is_null() {
        (*reader).state = XML_TEXTREADER_ELEMENT;
    }
}
#[c2rust::src_loc = "760:1"]
unsafe extern "C" fn xmlTextReaderEndElementNs(
    mut ctx: *mut std::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).endElementNs).is_some() {
        ((*reader).endElementNs).expect("non-null function pointer")(ctx, localname, prefix, URI);
    }
}
#[c2rust::src_loc = "786:1"]
unsafe extern "C" fn xmlTextReaderCharacters(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).characters).is_some() {
        ((*reader).characters).expect("non-null function pointer")(ctx, ch, len);
    }
}
#[c2rust::src_loc = "808:1"]
unsafe extern "C" fn xmlTextReaderCDataBlock(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctxt)._private as xmlTextReaderPtr;
    if !reader.is_null() && ((*reader).cdataBlock).is_some() {
        ((*reader).cdataBlock).expect("non-null function pointer")(ctx, ch, len);
    }
}
#[c2rust::src_loc = "831:1"]
unsafe extern "C" fn xmlTextReaderPushData(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut inbuf: xmlBufPtr = 0 as *mut xmlBuf;
    let mut val: std::ffi::c_int = 0;
    let mut s: std::ffi::c_int = 0;
    let mut oldstate: xmlTextReaderState = XML_TEXTREADER_START;
    let mut alloc: std::ffi::c_int = 0;
    if ((*reader).input).is_null() || ((*(*reader).input).buffer).is_null() {
        return -(1 as std::ffi::c_int);
    }
    oldstate = (*reader).state;
    (*reader).state = XML_TEXTREADER_NONE;
    inbuf = (*(*reader).input).buffer;
    alloc = xmlBufGetAllocationScheme(inbuf);
    while (*reader).state as std::ffi::c_int == XML_TEXTREADER_NONE as std::ffi::c_int {
        if xmlBufUse(inbuf) < ((*reader).cur).wrapping_add(CHUNK_SIZE as std::ffi::c_uint) as size_t
        {
            if !((*reader).mode != XML_TEXTREADER_MODE_EOF as std::ffi::c_int) {
                break;
            }
            val = xmlParserInputBufferRead((*reader).input, 4096 as std::ffi::c_int);
            if val == 0 as std::ffi::c_int && alloc == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int
            {
                if xmlBufUse(inbuf) == (*reader).cur as size_t {
                    (*reader).mode = XML_TEXTREADER_MODE_EOF as std::ffi::c_int;
                    (*reader).state = oldstate;
                }
            } else if val < 0 as std::ffi::c_int {
                (*reader).mode = XML_TEXTREADER_MODE_EOF as std::ffi::c_int;
                (*reader).state = oldstate;
                if oldstate as std::ffi::c_int != XML_TEXTREADER_START as std::ffi::c_int
                    || !((*(*reader).ctxt).myDoc).is_null()
                {
                    return val;
                }
            } else if val == 0 as std::ffi::c_int {
                (*reader).mode = XML_TEXTREADER_MODE_EOF as std::ffi::c_int;
                break;
            }
        }
        if xmlBufUse(inbuf)
            >= ((*reader).cur).wrapping_add(CHUNK_SIZE as std::ffi::c_uint) as size_t
        {
            val = xmlParseChunk(
                (*reader).ctxt,
                (xmlBufContent(inbuf as *const xmlBuf) as *const std::ffi::c_char)
                    .offset((*reader).cur as isize),
                CHUNK_SIZE,
                0 as std::ffi::c_int,
            );
            (*reader).cur = ((*reader).cur).wrapping_add(CHUNK_SIZE as std::ffi::c_uint);
            if val != 0 as std::ffi::c_int {
                (*(*reader).ctxt).wellFormed = 0 as std::ffi::c_int;
            }
            if (*(*reader).ctxt).wellFormed == 0 as std::ffi::c_int {
                break;
            }
        } else {
            s = (xmlBufUse(inbuf)).wrapping_sub((*reader).cur as size_t) as std::ffi::c_int;
            val = xmlParseChunk(
                (*reader).ctxt,
                (xmlBufContent(inbuf as *const xmlBuf) as *const std::ffi::c_char)
                    .offset((*reader).cur as isize),
                s,
                0 as std::ffi::c_int,
            );
            (*reader).cur = ((*reader).cur).wrapping_add(s as std::ffi::c_uint);
            if val != 0 as std::ffi::c_int {
                (*(*reader).ctxt).wellFormed = 0 as std::ffi::c_int;
            }
            break;
        }
    }
    if (*reader).mode == XML_TEXTREADER_MODE_INTERACTIVE as std::ffi::c_int {
        if alloc != XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int {
            if (*reader).cur >= 4096 as std::ffi::c_uint
                && (xmlBufUse(inbuf)).wrapping_sub((*reader).cur as size_t) <= CHUNK_SIZE as size_t
            {
                val = xmlBufShrink(inbuf, (*reader).cur as size_t) as std::ffi::c_int;
                if val >= 0 as std::ffi::c_int {
                    (*reader).cur = ((*reader).cur).wrapping_sub(val as std::ffi::c_uint);
                }
            }
        }
    } else if (*reader).mode == XML_TEXTREADER_MODE_EOF as std::ffi::c_int {
        if (*reader).state as std::ffi::c_int != XML_TEXTREADER_DONE as std::ffi::c_int {
            s = (xmlBufUse(inbuf)).wrapping_sub((*reader).cur as size_t) as std::ffi::c_int;
            val = xmlParseChunk(
                (*reader).ctxt,
                (xmlBufContent(inbuf as *const xmlBuf) as *const std::ffi::c_char)
                    .offset((*reader).cur as isize),
                s,
                1 as std::ffi::c_int,
            );
            (*reader).cur = xmlBufUse(inbuf) as std::ffi::c_uint;
            (*reader).state = XML_TEXTREADER_DONE;
            if val != 0 as std::ffi::c_int {
                if (*(*reader).ctxt).wellFormed != 0 {
                    (*(*reader).ctxt).wellFormed = 0 as std::ffi::c_int;
                } else {
                    return -(1 as std::ffi::c_int);
                }
            }
        }
    }
    (*reader).state = oldstate;
    if (*(*reader).ctxt).wellFormed == 0 as std::ffi::c_int {
        (*reader).mode = XML_TEXTREADER_MODE_EOF as std::ffi::c_int;
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "950:1"]
unsafe extern "C" fn xmlTextReaderValidatePush(mut reader: xmlTextReaderPtr) {
    let mut node: xmlNodePtr = (*reader).node;
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_DTD as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).ctxt).is_null()
        && (*(*reader).ctxt).validate == 1 as std::ffi::c_int
    {
        if ((*node).ns).is_null() || ((*(*node).ns).prefix).is_null() {
            (*(*reader).ctxt).valid &= xmlValidatePushElement(
                &mut (*(*reader).ctxt).vctxt,
                (*(*reader).ctxt).myDoc,
                node,
                (*node).name,
            );
        } else {
            let mut qname: *mut xmlChar = 0 as *mut xmlChar;
            qname = xmlStrdup((*(*node).ns).prefix);
            qname = xmlStrcat(
                qname,
                b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            qname = xmlStrcat(qname, (*node).name);
            (*(*reader).ctxt).valid &= xmlValidatePushElement(
                &mut (*(*reader).ctxt).vctxt,
                (*(*reader).ctxt).myDoc,
                node,
                qname,
            );
            if !qname.is_null() {
                xmlFree.expect("non-null function pointer")(qname as *mut std::ffi::c_void);
            }
        }
    }
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_RNG as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).rngValidCtxt).is_null()
    {
        let mut ret: std::ffi::c_int = 0;
        if !((*reader).rngFullNode).is_null() {
            return;
        }
        ret = xmlRelaxNGValidatePushElement((*reader).rngValidCtxt, (*(*reader).ctxt).myDoc, node);
        if ret == 0 as std::ffi::c_int {
            node = xmlTextReaderExpand(reader);
            if node.is_null() {
                ret = -(1 as std::ffi::c_int);
            } else {
                ret = xmlRelaxNGValidateFullElement(
                    (*reader).rngValidCtxt,
                    (*(*reader).ctxt).myDoc,
                    node,
                );
                (*reader).rngFullNode = node;
            }
        }
        if ret != 1 as std::ffi::c_int {
            (*reader).rngValidErrors += 1;
        }
    }
}
#[c2rust::src_loc = "1011:1"]
unsafe extern "C" fn xmlTextReaderValidateCData(
    mut reader: xmlTextReaderPtr,
    mut data: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_DTD as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).ctxt).is_null()
        && (*(*reader).ctxt).validate == 1 as std::ffi::c_int
    {
        (*(*reader).ctxt).valid &= xmlValidatePushCData(&mut (*(*reader).ctxt).vctxt, data, len);
    }
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_RNG as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).rngValidCtxt).is_null()
    {
        let mut ret: std::ffi::c_int = 0;
        if !((*reader).rngFullNode).is_null() {
            return;
        }
        ret = xmlRelaxNGValidatePushCData((*reader).rngValidCtxt, data, len);
        if ret != 1 as std::ffi::c_int {
            (*reader).rngValidErrors += 1;
        }
    }
}
#[c2rust::src_loc = "1040:1"]
unsafe extern "C" fn xmlTextReaderValidatePop(mut reader: xmlTextReaderPtr) {
    let mut node: xmlNodePtr = (*reader).node;
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_DTD as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).ctxt).is_null()
        && (*(*reader).ctxt).validate == 1 as std::ffi::c_int
    {
        if ((*node).ns).is_null() || ((*(*node).ns).prefix).is_null() {
            (*(*reader).ctxt).valid &= xmlValidatePopElement(
                &mut (*(*reader).ctxt).vctxt,
                (*(*reader).ctxt).myDoc,
                node,
                (*node).name,
            );
        } else {
            let mut qname: *mut xmlChar = 0 as *mut xmlChar;
            qname = xmlStrdup((*(*node).ns).prefix);
            qname = xmlStrcat(
                qname,
                b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            qname = xmlStrcat(qname, (*node).name);
            (*(*reader).ctxt).valid &= xmlValidatePopElement(
                &mut (*(*reader).ctxt).vctxt,
                (*(*reader).ctxt).myDoc,
                node,
                qname,
            );
            if !qname.is_null() {
                xmlFree.expect("non-null function pointer")(qname as *mut std::ffi::c_void);
            }
        }
    }
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_RNG as std::ffi::c_int as std::ffi::c_uint
        && !((*reader).rngValidCtxt).is_null()
    {
        let mut ret: std::ffi::c_int = 0;
        if !((*reader).rngFullNode).is_null() {
            if node == (*reader).rngFullNode {
                (*reader).rngFullNode = NULL as xmlNodePtr;
            }
            return;
        }
        ret = xmlRelaxNGValidatePopElement((*reader).rngValidCtxt, (*(*reader).ctxt).myDoc, node);
        if ret != 1 as std::ffi::c_int {
            (*reader).rngValidErrors += 1;
        }
    }
}
#[c2rust::src_loc = "1091:1"]
unsafe extern "C" fn xmlTextReaderValidateEntity(mut reader: xmlTextReaderPtr) {
    let mut oldnode: xmlNodePtr = (*reader).node;
    let mut node: xmlNodePtr = (*reader).node;
    let mut ctxt: xmlParserCtxtPtr = (*reader).ctxt;
    let mut current_block_32: u64;
    loop {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if ((*node).children).is_null()
                && !((*ctxt).sax).is_null()
                && ((*(*ctxt).sax).getEntity).is_some()
            {
                (*node).children = ((*(*ctxt).sax).getEntity).expect("non-null function pointer")(
                    ctxt as *mut std::ffi::c_void,
                    (*node).name,
                ) as xmlNodePtr as *mut _xmlNode;
            }
            if !((*node).children).is_null()
                && (*(*node).children).type_0 as std::ffi::c_uint
                    == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                && !((*(*node).children).children).is_null()
            {
                xmlTextReaderEntPush(reader, node);
                node = (*(*node).children).children as xmlNodePtr;
                current_block_32 = 16668937799742929182;
            } else {
                if node == oldnode {
                    break;
                }
                current_block_32 = 18189744755114762301;
            }
        } else {
            if (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                (*reader).node = node;
                xmlTextReaderValidatePush(reader);
            } else if (*node).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*node).type_0 as std::ffi::c_uint
                    == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                xmlTextReaderValidateCData(reader, (*node).content, xmlStrlen((*node).content));
            }
            if !((*node).children).is_null() {
                node = (*node).children as xmlNodePtr;
                current_block_32 = 16668937799742929182;
            } else {
                if (*node).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlTextReaderValidatePop(reader);
                }
                current_block_32 = 18189744755114762301;
            }
        }
        match current_block_32 {
            18189744755114762301 => {
                if !((*node).next).is_null() {
                    node = (*node).next as xmlNodePtr;
                } else {
                    loop {
                        node = (*node).parent as xmlNodePtr;
                        if (*node).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                            if (*reader).entNr == 0 as std::ffi::c_int {
                                loop {
                                    tmp = (*node).last as xmlNodePtr;
                                    if tmp.is_null() {
                                        break;
                                    }
                                    if !((*tmp).extra as std::ffi::c_int & NODE_IS_PRESERVED
                                        == 0 as std::ffi::c_int)
                                    {
                                        break;
                                    }
                                    xmlUnlinkNode(tmp);
                                    xmlTextReaderFreeNode(reader, tmp);
                                }
                            }
                            (*reader).node = node;
                            xmlTextReaderValidatePop(reader);
                        }
                        if (*node).type_0 as std::ffi::c_uint
                            == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                            && !((*reader).ent).is_null()
                            && (*(*reader).ent).children == node
                        {
                            node = xmlTextReaderEntPop(reader);
                        }
                        if node == oldnode {
                            break;
                        }
                        if !((*node).next).is_null() {
                            node = (*node).next as xmlNodePtr;
                            break;
                        } else if !(!node.is_null() && node != oldnode) {
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
        if !(!node.is_null() && node != oldnode) {
            break;
        }
    }
    (*reader).node = oldnode;
}
#[c2rust::src_loc = "1189:1"]
unsafe extern "C" fn xmlTextReaderGetSuccessor(mut cur: xmlNodePtr) -> xmlNodePtr {
    if cur.is_null() {
        return 0 as xmlNodePtr;
    }
    if !((*cur).next).is_null() {
        return (*cur).next as xmlNodePtr;
    }
    loop {
        cur = (*cur).parent as xmlNodePtr;
        if cur.is_null() {
            break;
        }
        if !((*cur).next).is_null() {
            return (*cur).next as xmlNodePtr;
        }
        if cur.is_null() {
            break;
        }
    }
    return cur;
}
#[c2rust::src_loc = "1212:1"]
unsafe extern "C" fn xmlTextReaderDoExpand(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut val: std::ffi::c_int = 0;
    if reader.is_null() || ((*reader).node).is_null() || ((*reader).ctxt).is_null() {
        return -(1 as std::ffi::c_int);
    }
    loop {
        if (*(*reader).ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if !(xmlTextReaderGetSuccessor((*reader).node)).is_null() {
            return 1 as std::ffi::c_int;
        }
        if (*(*reader).ctxt).nodeNr < (*reader).depth {
            return 1 as std::ffi::c_int;
        }
        if (*reader).mode == XML_TEXTREADER_MODE_EOF as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        val = xmlTextReaderPushData(reader);
        if val < 0 as std::ffi::c_int {
            (*reader).mode = XML_TEXTREADER_MODE_ERROR as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        if !((*reader).mode != XML_TEXTREADER_MODE_EOF as std::ffi::c_int) {
            break;
        }
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1246:1"]
unsafe extern "C" fn xmlTextReaderCollectSiblings(mut node: xmlNodePtr) -> *mut xmlChar {
    let mut buffer: xmlBufferPtr = 0 as *mut xmlBuffer;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    buffer = xmlBufferCreate();
    if buffer.is_null() {
        return NULL as *mut xmlChar;
    }
    while !node.is_null() {
        match (*node).type_0 as std::ffi::c_uint {
            3 | 4 => {
                xmlBufferCat(buffer, (*node).content);
            }
            1 => {
                let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                tmp = xmlTextReaderCollectSiblings((*node).children as xmlNodePtr);
                xmlBufferCat(buffer, tmp);
                xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            }
            _ => {}
        }
        node = (*node).next as xmlNodePtr;
    }
    ret = (*buffer).content;
    (*buffer).content = NULL as *mut xmlChar;
    xmlBufferFree(buffer);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1293:1"]
pub unsafe extern "C" fn xmlTextReaderRead(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut val: std::ffi::c_int = 0;
    let mut olddepth: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldstate: xmlTextReaderState = XML_TEXTREADER_START;
    let mut oldnode: xmlNodePtr = NULL as xmlNodePtr;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*reader).curnode = NULL as xmlNodePtr;
    if !((*reader).doc).is_null() {
        return xmlTextReaderReadTree(reader);
    }
    if ((*reader).ctxt).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*reader).mode == XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int {
        (*reader).mode = XML_TEXTREADER_MODE_INTERACTIVE as std::ffi::c_int;
        loop {
            val = xmlTextReaderPushData(reader);
            if val < 0 as std::ffi::c_int {
                (*reader).mode = XML_TEXTREADER_MODE_ERROR as std::ffi::c_int;
                (*reader).state = XML_TEXTREADER_ERROR;
                return -(1 as std::ffi::c_int);
            }
            if !(((*(*reader).ctxt).node).is_null()
                && ((*reader).mode != XML_TEXTREADER_MODE_EOF as std::ffi::c_int
                    && (*reader).state as std::ffi::c_int
                        != XML_TEXTREADER_DONE as std::ffi::c_int))
            {
                break;
            }
        }
        if ((*(*reader).ctxt).node).is_null() {
            if !((*(*reader).ctxt).myDoc).is_null() {
                (*reader).node = (*(*(*reader).ctxt).myDoc).children as xmlNodePtr;
            }
            if ((*reader).node).is_null() {
                (*reader).mode = XML_TEXTREADER_MODE_ERROR as std::ffi::c_int;
                (*reader).state = XML_TEXTREADER_ERROR;
                return -(1 as std::ffi::c_int);
            }
            (*reader).state = XML_TEXTREADER_ELEMENT;
        } else {
            if !((*(*reader).ctxt).myDoc).is_null() {
                (*reader).node = (*(*(*reader).ctxt).myDoc).children as xmlNodePtr;
            }
            if ((*reader).node).is_null() {
                (*reader).node = *((*(*reader).ctxt).nodeTab).offset(0 as std::ffi::c_int as isize);
            }
            (*reader).state = XML_TEXTREADER_ELEMENT;
        }
        (*reader).depth = 0 as std::ffi::c_int;
        (*(*reader).ctxt).parseMode = XML_PARSE_READER;
        current_block = 11706937937385085332;
    } else {
        oldstate = (*reader).state;
        olddepth = (*(*reader).ctxt).nodeNr;
        oldnode = (*reader).node;
        current_block = 12508600668321678874;
    }
    '_get_next_node: loop {
        match current_block {
            12508600668321678874 => {
                if ((*reader).node).is_null() {
                    if (*reader).mode == XML_TEXTREADER_MODE_EOF as std::ffi::c_int {
                        return 0 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                }
                while !((*reader).node).is_null()
                    && ((*(*reader).node).next).is_null()
                    && (*(*reader).ctxt).nodeNr == olddepth
                    && (oldstate as std::ffi::c_int == XML_TEXTREADER_BACKTRACK as std::ffi::c_int
                        || ((*(*reader).node).children).is_null()
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                        || !((*(*reader).node).children).is_null()
                            && (*(*(*reader).node).children).type_0 as std::ffi::c_uint
                                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                            && ((*(*(*reader).node).children).next).is_null()
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
                    && (((*(*reader).ctxt).node).is_null()
                        || (*(*reader).ctxt).node == (*reader).node
                        || (*(*reader).ctxt).node == (*(*reader).node).parent)
                    && (*(*reader).ctxt).instate as std::ffi::c_int
                        != XML_PARSER_EOF as std::ffi::c_int
                {
                    val = xmlTextReaderPushData(reader);
                    if val < 0 as std::ffi::c_int {
                        (*reader).mode = XML_TEXTREADER_MODE_ERROR as std::ffi::c_int;
                        (*reader).state = XML_TEXTREADER_ERROR;
                        return -(1 as std::ffi::c_int);
                    }
                    if ((*reader).node).is_null() {
                        break '_get_next_node;
                    }
                }
                if oldstate as std::ffi::c_int != XML_TEXTREADER_BACKTRACK as std::ffi::c_int {
                    if !((*(*reader).node).children).is_null()
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        (*reader).node = (*(*reader).node).children as xmlNodePtr;
                        (*reader).depth += 1;
                        (*reader).state = XML_TEXTREADER_ELEMENT;
                        current_block = 11706937937385085332;
                        continue;
                    }
                }
                if !((*(*reader).node).next).is_null() {
                    if oldstate as std::ffi::c_int == XML_TEXTREADER_ELEMENT as std::ffi::c_int
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        && ((*(*reader).node).children).is_null()
                        && (*(*reader).node).extra as std::ffi::c_int & NODE_IS_EMPTY
                            == 0 as std::ffi::c_int
                        && (*reader).in_xinclude <= 0 as std::ffi::c_int
                    {
                        (*reader).state = XML_TEXTREADER_END;
                        current_block = 11706937937385085332;
                    } else {
                        if (*reader).validate as std::ffi::c_uint != 0
                            && (*(*reader).node).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            xmlTextReaderValidatePop(reader);
                        }
                        if (*reader).preserves > 0 as std::ffi::c_int
                            && (*(*reader).node).extra as std::ffi::c_int & NODE_IS_SPRESERVED != 0
                        {
                            (*reader).preserves -= 1;
                        }
                        (*reader).node = (*(*reader).node).next as xmlNodePtr;
                        (*reader).state = XML_TEXTREADER_ELEMENT;
                        if (*reader).preserves == 0 as std::ffi::c_int
                            && (*reader).in_xinclude == 0 as std::ffi::c_int
                            && (*reader).entNr == 0 as std::ffi::c_int
                            && !((*(*reader).node).prev).is_null()
                            && (*(*(*reader).node).prev).type_0 as std::ffi::c_uint
                                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            let mut tmp: xmlNodePtr = (*(*reader).node).prev as xmlNodePtr;
                            if (*tmp).extra as std::ffi::c_int & NODE_IS_PRESERVED
                                == 0 as std::ffi::c_int
                            {
                                xmlUnlinkNode(tmp);
                                xmlTextReaderFreeNode(reader, tmp);
                            }
                        }
                        current_block = 11706937937385085332;
                    }
                } else if oldstate as std::ffi::c_int == XML_TEXTREADER_ELEMENT as std::ffi::c_int
                    && (*(*reader).node).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && ((*(*reader).node).children).is_null()
                    && (*(*reader).node).extra as std::ffi::c_int & NODE_IS_EMPTY
                        == 0 as std::ffi::c_int
                {
                    (*reader).state = XML_TEXTREADER_END;
                    current_block = 11706937937385085332;
                } else {
                    if (*reader).validate as std::ffi::c_uint
                        != XML_TEXTREADER_NOT_VALIDATE as std::ffi::c_int as std::ffi::c_uint
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        xmlTextReaderValidatePop(reader);
                    }
                    if (*reader).preserves > 0 as std::ffi::c_int
                        && (*(*reader).node).extra as std::ffi::c_int & NODE_IS_SPRESERVED != 0
                    {
                        (*reader).preserves -= 1;
                    }
                    (*reader).node = (*(*reader).node).parent as xmlNodePtr;
                    if ((*reader).node).is_null()
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if (*reader).mode != XML_TEXTREADER_MODE_EOF as std::ffi::c_int {
                            val = xmlParseChunk(
                                (*reader).ctxt,
                                b"\0" as *const u8 as *const std::ffi::c_char,
                                0 as std::ffi::c_int,
                                1 as std::ffi::c_int,
                            );
                            (*reader).state = XML_TEXTREADER_DONE;
                            if val != 0 as std::ffi::c_int {
                                return -(1 as std::ffi::c_int);
                            }
                        }
                        (*reader).node = NULL as xmlNodePtr;
                        (*reader).depth = -(1 as std::ffi::c_int);
                        if !oldnode.is_null()
                            && (*reader).preserves == 0 as std::ffi::c_int
                            && (*reader).in_xinclude == 0 as std::ffi::c_int
                            && (*reader).entNr == 0 as std::ffi::c_int
                            && (*oldnode).type_0 as std::ffi::c_uint
                                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                            && (*oldnode).extra as std::ffi::c_int & NODE_IS_PRESERVED
                                == 0 as std::ffi::c_int
                        {
                            xmlUnlinkNode(oldnode);
                            xmlTextReaderFreeNode(reader, oldnode);
                        }
                        break;
                    } else {
                        if (*reader).preserves == 0 as std::ffi::c_int
                            && (*reader).in_xinclude == 0 as std::ffi::c_int
                            && (*reader).entNr == 0 as std::ffi::c_int
                            && !((*(*reader).node).last).is_null()
                            && (*(*(*reader).node).last).extra as std::ffi::c_int
                                & NODE_IS_PRESERVED
                                == 0 as std::ffi::c_int
                        {
                            let mut tmp_0: xmlNodePtr = (*(*reader).node).last as xmlNodePtr;
                            xmlUnlinkNode(tmp_0);
                            xmlTextReaderFreeNode(reader, tmp_0);
                        }
                        (*reader).depth -= 1;
                        (*reader).state = XML_TEXTREADER_BACKTRACK;
                        current_block = 11706937937385085332;
                    }
                }
            }
            _ => {
                if !((*reader).node).is_null()
                    && ((*(*reader).node).next).is_null()
                    && ((*(*reader).node).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint)
                {
                    if (xmlTextReaderExpand(reader)).is_null() {
                        return -(1 as std::ffi::c_int);
                    }
                }
                if (*reader).xinclude != 0
                    && !((*reader).node).is_null()
                    && (*(*reader).node).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && !((*(*reader).node).ns).is_null()
                    && (xmlStrEqual(
                        (*(*(*reader).node).ns).href,
                        XINCLUDE_NS.as_ptr() as *const xmlChar,
                    ) != 0
                        || xmlStrEqual(
                            (*(*(*reader).node).ns).href,
                            XINCLUDE_OLD_NS.as_ptr() as *const xmlChar,
                        ) != 0)
                {
                    if ((*reader).xincctxt).is_null() {
                        (*reader).xincctxt = xmlXIncludeNewContext((*(*reader).ctxt).myDoc);
                        xmlXIncludeSetFlags(
                            (*reader).xincctxt,
                            (*reader).parserFlags & !(XML_PARSE_NOXINCNODE as std::ffi::c_int),
                        );
                    }
                    if (xmlTextReaderExpand(reader)).is_null() {
                        return -(1 as std::ffi::c_int);
                    }
                    xmlXIncludeProcessNode((*reader).xincctxt, (*reader).node);
                }
                if !((*reader).node).is_null()
                    && (*(*reader).node).type_0 as std::ffi::c_uint
                        == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                {
                    (*reader).in_xinclude += 1;
                    current_block = 12508600668321678874;
                } else if !((*reader).node).is_null()
                    && (*(*reader).node).type_0 as std::ffi::c_uint
                        == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                {
                    (*reader).in_xinclude -= 1;
                    current_block = 12508600668321678874;
                } else {
                    if !((*reader).node).is_null()
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*reader).ctxt).is_null()
                        && (*(*reader).ctxt).replaceEntities == 1 as std::ffi::c_int
                    {
                        if ((*(*reader).node).children).is_null()
                            && !((*(*reader).ctxt).sax).is_null()
                            && ((*(*(*reader).ctxt).sax).getEntity).is_some()
                        {
                            (*(*reader).node).children = ((*(*(*reader).ctxt).sax).getEntity)
                                .expect("non-null function pointer")(
                                (*reader).ctxt as *mut std::ffi::c_void,
                                (*(*reader).node).name,
                            ) as xmlNodePtr
                                as *mut _xmlNode;
                        }
                        if !((*(*reader).node).children).is_null()
                            && (*(*(*reader).node).children).type_0 as std::ffi::c_uint
                                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                            && !((*(*(*reader).node).children).children).is_null()
                        {
                            xmlTextReaderEntPush(reader, (*reader).node);
                            (*reader).node = (*(*(*reader).node).children).children as xmlNodePtr;
                        }
                    } else if !((*reader).node).is_null()
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*reader).ctxt).is_null()
                        && (*reader).validate as std::ffi::c_uint != 0
                    {
                        xmlTextReaderValidateEntity(reader);
                    }
                    if !((*reader).node).is_null()
                        && (*(*reader).node).type_0 as std::ffi::c_uint
                            == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                        && !((*reader).ent).is_null()
                        && (*(*reader).ent).children == (*reader).node
                    {
                        (*reader).node = xmlTextReaderEntPop(reader);
                        (*reader).depth += 1;
                        current_block = 12508600668321678874;
                    } else {
                        if (*reader).validate as std::ffi::c_uint
                            != XML_TEXTREADER_NOT_VALIDATE as std::ffi::c_int as std::ffi::c_uint
                            && !((*reader).node).is_null()
                        {
                            let mut node: xmlNodePtr = (*reader).node;
                            if (*node).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                                && ((*reader).state as std::ffi::c_int
                                    != XML_TEXTREADER_END as std::ffi::c_int
                                    && (*reader).state as std::ffi::c_int
                                        != XML_TEXTREADER_BACKTRACK as std::ffi::c_int)
                            {
                                xmlTextReaderValidatePush(reader);
                            } else if (*node).type_0 as std::ffi::c_uint
                                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                                || (*node).type_0 as std::ffi::c_uint
                                    == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                            {
                                xmlTextReaderValidateCData(
                                    reader,
                                    (*node).content,
                                    xmlStrlen((*node).content),
                                );
                            }
                        }
                        if (*reader).patternNr > 0 as std::ffi::c_int
                            && (*reader).state as std::ffi::c_int
                                != XML_TEXTREADER_END as std::ffi::c_int
                            && (*reader).state as std::ffi::c_int
                                != XML_TEXTREADER_BACKTRACK as std::ffi::c_int
                        {
                            let mut i: std::ffi::c_int = 0;
                            i = 0 as std::ffi::c_int;
                            while i < (*reader).patternNr {
                                if xmlPatternMatch(
                                    *((*reader).patternTab).offset(i as isize),
                                    (*reader).node,
                                ) == 1 as std::ffi::c_int
                                {
                                    xmlTextReaderPreserve(reader);
                                    break;
                                } else {
                                    i += 1;
                                }
                            }
                        }
                        if (*reader).validate as std::ffi::c_uint
                            == XML_TEXTREADER_VALIDATE_XSD as std::ffi::c_int as std::ffi::c_uint
                            && (*reader).xsdValidErrors == 0 as std::ffi::c_int
                            && !((*reader).xsdValidCtxt).is_null()
                        {
                            (*reader).xsdValidErrors =
                                (xmlSchemaIsValid((*reader).xsdValidCtxt) == 0) as std::ffi::c_int;
                        }
                        return 1 as std::ffi::c_int;
                    }
                }
            }
        }
    }
    (*reader).state = XML_TEXTREADER_DONE;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1631:1"]
pub unsafe extern "C" fn xmlTextReaderReadState(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return (*reader).mode;
}
#[no_mangle]
#[c2rust::src_loc = "1648:1"]
pub unsafe extern "C" fn xmlTextReaderExpand(mut reader: xmlTextReaderPtr) -> xmlNodePtr {
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as xmlNodePtr;
    }
    if !((*reader).doc).is_null() {
        return (*reader).node;
    }
    if ((*reader).ctxt).is_null() {
        return 0 as xmlNodePtr;
    }
    if xmlTextReaderDoExpand(reader) < 0 as std::ffi::c_int {
        return 0 as xmlNodePtr;
    }
    return (*reader).node;
}
#[no_mangle]
#[c2rust::src_loc = "1671:1"]
pub unsafe extern "C" fn xmlTextReaderNext(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).doc).is_null() {
        return xmlTextReaderNextTree(reader);
    }
    cur = (*reader).node;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlTextReaderRead(reader);
    }
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int
        || (*reader).state as std::ffi::c_int == XML_TEXTREADER_BACKTRACK as std::ffi::c_int
    {
        return xmlTextReaderRead(reader);
    }
    if (*cur).extra as std::ffi::c_int & NODE_IS_EMPTY != 0 {
        return xmlTextReaderRead(reader);
    }
    loop {
        ret = xmlTextReaderRead(reader);
        if ret != 1 as std::ffi::c_int {
            return ret;
        }
        if !((*reader).node != cur) {
            break;
        }
    }
    return xmlTextReaderRead(reader);
}
#[no_mangle]
#[c2rust::src_loc = "1706:1"]
pub unsafe extern "C" fn xmlTextReaderReadInnerXml(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut resbuf: *mut xmlChar = 0 as *mut xmlChar;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut cur_node: xmlNodePtr = 0 as *mut xmlNode;
    let mut buff: xmlBufferPtr = 0 as *mut xmlBuffer;
    let mut buff2: xmlBufferPtr = 0 as *mut xmlBuffer;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    if (xmlTextReaderExpand(reader)).is_null() {
        return NULL as *mut xmlChar;
    }
    doc = (*(*reader).node).doc as xmlDocPtr;
    buff = xmlBufferCreate();
    cur_node = (*(*reader).node).children as xmlNodePtr;
    while !cur_node.is_null() {
        node = xmlDocCopyNode(cur_node, doc, 1 as std::ffi::c_int);
        buff2 = xmlBufferCreate();
        if xmlNodeDump(buff2, doc, node, 0 as std::ffi::c_int, 0 as std::ffi::c_int)
            == -(1 as std::ffi::c_int)
        {
            xmlFreeNode(node);
            xmlBufferFree(buff2);
            xmlBufferFree(buff);
            return NULL as *mut xmlChar;
        }
        xmlBufferCat(buff, (*buff2).content);
        xmlFreeNode(node);
        xmlBufferFree(buff2);
        cur_node = (*cur_node).next as xmlNodePtr;
    }
    resbuf = (*buff).content;
    (*buff).content = NULL as *mut xmlChar;
    xmlBufferFree(buff);
    return resbuf;
}
#[no_mangle]
#[c2rust::src_loc = "1753:1"]
pub unsafe extern "C" fn xmlTextReaderReadOuterXml(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut resbuf: *mut xmlChar = 0 as *mut xmlChar;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut buff: xmlBufferPtr = 0 as *mut xmlBuffer;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    if (xmlTextReaderExpand(reader)).is_null() {
        return NULL as *mut xmlChar;
    }
    node = (*reader).node;
    doc = (*node).doc as xmlDocPtr;
    if (*node).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        node = xmlCopyDtd(node as xmlDtdPtr) as xmlNodePtr;
    } else {
        node = xmlDocCopyNode(node, doc, 1 as std::ffi::c_int);
    }
    buff = xmlBufferCreate();
    if xmlNodeDump(buff, doc, node, 0 as std::ffi::c_int, 0 as std::ffi::c_int)
        == -(1 as std::ffi::c_int)
    {
        xmlFreeNode(node);
        xmlBufferFree(buff);
        return NULL as *mut xmlChar;
    }
    resbuf = (*buff).content;
    (*buff).content = NULL as *mut xmlChar;
    xmlFreeNode(node);
    xmlBufferFree(buff);
    return resbuf;
}
#[no_mangle]
#[c2rust::src_loc = "1798:1"]
pub unsafe extern "C" fn xmlTextReaderReadString(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    node = if !((*reader).curnode).is_null() {
        (*reader).curnode
    } else {
        (*reader).node
    };
    match (*node).type_0 as std::ffi::c_uint {
        3 => {
            if !((*node).content).is_null() {
                return xmlStrdup((*node).content);
            }
        }
        1 => {
            if xmlTextReaderDoExpand(reader) != -(1 as std::ffi::c_int) {
                return xmlTextReaderCollectSiblings((*node).children as xmlNodePtr);
            }
        }
        2 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xmlreader.c\0" as *const u8 as *const std::ffi::c_char,
                1818 as std::ffi::c_int,
            );
        }
        _ => {}
    }
    return 0 as *mut xmlChar;
}
#[c2rust::src_loc = "1893:1"]
unsafe extern "C" fn xmlTextReaderNextTree(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if ((*reader).node).is_null() {
        if ((*(*reader).doc).children).is_null() {
            (*reader).state = XML_TEXTREADER_END;
            return 0 as std::ffi::c_int;
        }
        (*reader).node = (*(*reader).doc).children as xmlNodePtr;
        (*reader).state = XML_TEXTREADER_START;
        return 1 as std::ffi::c_int;
    }
    if (*reader).state as std::ffi::c_int != XML_TEXTREADER_BACKTRACK as std::ffi::c_int {
        if !((*(*reader).node).next).is_null() {
            (*reader).node = (*(*reader).node).next as xmlNodePtr;
            (*reader).state = XML_TEXTREADER_START;
            return 1 as std::ffi::c_int;
        }
        (*reader).state = XML_TEXTREADER_BACKTRACK;
        xmlTextReaderRead(reader);
    }
    if !((*(*reader).node).next).is_null() {
        (*reader).node = (*(*reader).node).next as xmlNodePtr;
        (*reader).state = XML_TEXTREADER_START;
        return 1 as std::ffi::c_int;
    }
    if !((*(*reader).node).parent).is_null() {
        if (*(*(*reader).node).parent).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            (*reader).state = XML_TEXTREADER_END;
            return 0 as std::ffi::c_int;
        }
        (*reader).node = (*(*reader).node).parent as xmlNodePtr;
        (*reader).depth -= 1;
        (*reader).state = XML_TEXTREADER_BACKTRACK;
        xmlTextReaderNextTree(reader);
    }
    (*reader).state = XML_TEXTREADER_END;
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1964:1"]
unsafe extern "C" fn xmlTextReaderReadTree(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut current_block: u64;
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    loop {
        if ((*reader).node).is_null() {
            if ((*(*reader).doc).children).is_null() {
                (*reader).state = XML_TEXTREADER_END;
                return 0 as std::ffi::c_int;
            }
            (*reader).node = (*(*reader).doc).children as xmlNodePtr;
            (*reader).state = XML_TEXTREADER_START;
        } else {
            if (*reader).state as std::ffi::c_int != XML_TEXTREADER_BACKTRACK as std::ffi::c_int
                && (*(*reader).node).type_0 as std::ffi::c_uint
                    != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*(*reader).node).type_0 as std::ffi::c_uint
                    != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                && (*(*reader).node).type_0 as std::ffi::c_uint
                    != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*(*reader).node).children).is_null() {
                    (*reader).node = (*(*reader).node).children as xmlNodePtr;
                    (*reader).depth += 1;
                    (*reader).state = XML_TEXTREADER_START;
                    current_block = 18111997491737181923;
                } else if (*(*reader).node).type_0 as std::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    (*reader).state = XML_TEXTREADER_BACKTRACK;
                    current_block = 18111997491737181923;
                } else {
                    current_block = 12800627514080957624;
                }
            } else {
                current_block = 12800627514080957624;
            }
            match current_block {
                18111997491737181923 => {}
                _ => {
                    if !((*(*reader).node).next).is_null() {
                        (*reader).node = (*(*reader).node).next as xmlNodePtr;
                        (*reader).state = XML_TEXTREADER_START;
                    } else if !((*(*reader).node).parent).is_null() {
                        if (*(*(*reader).node).parent).type_0 as std::ffi::c_uint
                            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            || (*(*(*reader).node).parent).type_0 as std::ffi::c_uint
                                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            (*reader).state = XML_TEXTREADER_END;
                            return 0 as std::ffi::c_int;
                        }
                        (*reader).node = (*(*reader).node).parent as xmlNodePtr;
                        (*reader).depth -= 1;
                        (*reader).state = XML_TEXTREADER_BACKTRACK;
                    } else {
                        (*reader).state = XML_TEXTREADER_END;
                    }
                }
            }
        }
        if !((*(*reader).node).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
            || (*(*reader).node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
        {
            break;
        }
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2038:1"]
pub unsafe extern "C" fn xmlTextReaderNextSibling(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).doc).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if ((*reader).node).is_null() {
        return xmlTextReaderNextTree(reader);
    }
    if !((*(*reader).node).next).is_null() {
        (*reader).node = (*(*reader).node).next as xmlNodePtr;
        (*reader).state = XML_TEXTREADER_START;
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2076:1"]
pub unsafe extern "C" fn xmlNewTextReader(
    mut input: xmlParserInputBufferPtr,
    mut URI: *const std::ffi::c_char,
) -> xmlTextReaderPtr {
    let mut ret: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    if input.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlTextReader>() as size_t
    ) as xmlTextReaderPtr;
    if ret.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewTextReader : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlTextReaderPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlTextReader>() as size_t,
    );
    (*ret).doc = NULL as xmlDocPtr;
    (*ret).entTab = NULL as *mut xmlNodePtr;
    (*ret).entMax = 0 as std::ffi::c_int;
    (*ret).entNr = 0 as std::ffi::c_int;
    (*ret).input = input;
    (*ret).buffer = xmlBufCreateSize(100 as size_t);
    if ((*ret).buffer).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewTextReader : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlTextReaderPtr;
    }
    xmlBufSetAllocationScheme((*ret).buffer, XML_BUFFER_ALLOC_BOUNDED);
    (*ret).sax = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSAXHandler>() as size_t,
    ) as *mut xmlSAXHandler as xmlSAXHandlerPtr;
    if ((*ret).sax).is_null() {
        xmlBufFree((*ret).buffer);
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewTextReader : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlTextReaderPtr;
    }
    xmlSAXVersion((*ret).sax as *mut xmlSAXHandler, 2 as std::ffi::c_int);
    (*ret).startElement = (*(*ret).sax).startElement;
    (*(*ret).sax).startElement = Some(
        xmlTextReaderStartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*ret).endElement = (*(*ret).sax).endElement;
    (*(*ret).sax).endElement = Some(
        xmlTextReaderEndElement
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    if (*(*ret).sax).initialized == XML_SAX2_MAGIC {
        (*ret).startElementNs = (*(*ret).sax).startElementNs;
        (*(*ret).sax).startElementNs = Some(
            xmlTextReaderStartElementNs
                as unsafe extern "C" fn(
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
        ) as startElementNsSAX2Func;
        (*ret).endElementNs = (*(*ret).sax).endElementNs;
        (*(*ret).sax).endElementNs = Some(
            xmlTextReaderEndElementNs
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ) as endElementNsSAX2Func;
    } else {
        (*ret).startElementNs = ::core::mem::transmute::<libc::intptr_t, startElementNsSAX2Func>(
            NULL as libc::intptr_t,
        );
        (*ret).endElementNs =
            ::core::mem::transmute::<libc::intptr_t, endElementNsSAX2Func>(NULL as libc::intptr_t);
    }
    (*ret).characters = (*(*ret).sax).characters;
    (*(*ret).sax).characters = Some(
        xmlTextReaderCharacters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*(*ret).sax).ignorableWhitespace = Some(
        xmlTextReaderCharacters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*ret).cdataBlock = (*(*ret).sax).cdataBlock;
    (*(*ret).sax).cdataBlock = Some(
        xmlTextReaderCDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*ret).mode = XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int;
    (*ret).node = NULL as xmlNodePtr;
    (*ret).curnode = NULL as xmlNodePtr;
    if xmlBufUse((*(*ret).input).buffer) < 4 as size_t {
        xmlParserInputBufferRead(input, 4 as std::ffi::c_int);
    }
    if xmlBufUse((*(*ret).input).buffer) >= 4 as size_t {
        (*ret).ctxt = xmlCreatePushParserCtxt(
            (*ret).sax,
            NULL as *mut std::ffi::c_void,
            xmlBufContent((*(*ret).input).buffer as *const xmlBuf) as *const std::ffi::c_char,
            4 as std::ffi::c_int,
            URI,
        );
        (*ret).base = 0 as std::ffi::c_uint;
        (*ret).cur = 4 as std::ffi::c_uint;
    } else {
        (*ret).ctxt = xmlCreatePushParserCtxt(
            (*ret).sax,
            NULL as *mut std::ffi::c_void,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            URI,
        );
        (*ret).base = 0 as std::ffi::c_uint;
        (*ret).cur = 0 as std::ffi::c_uint;
    }
    if ((*ret).ctxt).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewTextReader : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufFree((*ret).buffer);
        xmlFree.expect("non-null function pointer")((*ret).sax as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlTextReaderPtr;
    }
    (*(*ret).ctxt).parseMode = XML_PARSE_READER;
    (*(*ret).ctxt)._private = ret as *mut std::ffi::c_void;
    (*(*ret).ctxt).linenumbers = 1 as std::ffi::c_int;
    (*(*ret).ctxt).dictNames = 1 as std::ffi::c_int;
    (*ret).allocs = XML_TEXTREADER_CTXT;
    (*(*ret).ctxt).docdict = 1 as std::ffi::c_int;
    (*ret).dict = (*(*ret).ctxt).dict;
    (*ret).xinclude = 0 as std::ffi::c_int;
    (*ret).patternMax = 0 as std::ffi::c_int;
    (*ret).patternTab = NULL as *mut xmlPatternPtr;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2190:1"]
pub unsafe extern "C" fn xmlNewTextReaderFilename(
    mut URI: *const std::ffi::c_char,
) -> xmlTextReaderPtr {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut ret: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut directory: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    input = xmlParserInputBufferCreateFilename(URI, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    ret = xmlNewTextReader(input, URI);
    if ret.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlTextReaderPtr;
    }
    (*ret).allocs |= XML_TEXTREADER_INPUT;
    if ((*(*ret).ctxt).directory).is_null() {
        directory = xmlParserGetDirectory(URI);
    }
    if ((*(*ret).ctxt).directory).is_null() && !directory.is_null() {
        (*(*ret).ctxt).directory = xmlStrdup(directory as *mut xmlChar) as *mut std::ffi::c_char;
    }
    if !directory.is_null() {
        xmlFree.expect("non-null function pointer")(directory as *mut std::ffi::c_void);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2220:1"]
pub unsafe extern "C" fn xmlFreeTextReader(mut reader: xmlTextReaderPtr) {
    if reader.is_null() {
        return;
    }
    if !((*reader).rngSchemas).is_null() {
        xmlRelaxNGFree((*reader).rngSchemas);
        (*reader).rngSchemas = NULL as xmlRelaxNGPtr;
    }
    if !((*reader).rngValidCtxt).is_null() {
        if (*reader).rngPreserveCtxt == 0 {
            xmlRelaxNGFreeValidCtxt((*reader).rngValidCtxt);
        }
        (*reader).rngValidCtxt = NULL as xmlRelaxNGValidCtxtPtr;
    }
    if !((*reader).xsdPlug).is_null() {
        xmlSchemaSAXUnplug((*reader).xsdPlug);
        (*reader).xsdPlug = NULL as xmlSchemaSAXPlugPtr;
    }
    if !((*reader).xsdValidCtxt).is_null() {
        if (*reader).xsdPreserveCtxt == 0 {
            xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
        }
        (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
    }
    if !((*reader).xsdSchemas).is_null() {
        xmlSchemaFree((*reader).xsdSchemas);
        (*reader).xsdSchemas = NULL as xmlSchemaPtr;
    }
    if !((*reader).xincctxt).is_null() {
        xmlXIncludeFreeContext((*reader).xincctxt);
    }
    if !((*reader).patternTab).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*reader).patternNr {
            if !(*((*reader).patternTab).offset(i as isize)).is_null() {
                xmlFreePattern(*((*reader).patternTab).offset(i as isize));
            }
            i += 1;
        }
        xmlFree.expect("non-null function pointer")((*reader).patternTab as *mut std::ffi::c_void);
    }
    if !((*reader).faketext).is_null() {
        xmlFreeNode((*reader).faketext);
    }
    if !((*reader).ctxt).is_null() {
        if (*reader).dict == (*(*reader).ctxt).dict {
            (*reader).dict = NULL as xmlDictPtr;
        }
        if !((*(*reader).ctxt).vctxt.vstateTab).is_null()
            && (*(*reader).ctxt).vctxt.vstateMax > 0 as std::ffi::c_int
        {
            while (*(*reader).ctxt).vctxt.vstateNr > 0 as std::ffi::c_int {
                xmlValidatePopElement(
                    &mut (*(*reader).ctxt).vctxt,
                    NULL as xmlDocPtr,
                    NULL as xmlNodePtr,
                    NULL as *const xmlChar,
                );
            }
            xmlFree.expect("non-null function pointer")(
                (*(*reader).ctxt).vctxt.vstateTab as *mut std::ffi::c_void,
            );
            (*(*reader).ctxt).vctxt.vstateTab = NULL as *mut xmlValidState;
            (*(*reader).ctxt).vctxt.vstateMax = 0 as std::ffi::c_int;
        }
        if !((*(*reader).ctxt).myDoc).is_null() {
            if (*reader).preserve == 0 as std::ffi::c_int {
                xmlTextReaderFreeDoc(reader, (*(*reader).ctxt).myDoc);
            }
            (*(*reader).ctxt).myDoc = NULL as xmlDocPtr;
        }
        if (*reader).allocs & XML_TEXTREADER_CTXT != 0 {
            xmlFreeParserCtxt((*reader).ctxt);
        }
    }
    if !((*reader).sax).is_null() {
        xmlFree.expect("non-null function pointer")((*reader).sax as *mut std::ffi::c_void);
    }
    if !((*reader).input).is_null() && (*reader).allocs & XML_TEXTREADER_INPUT != 0 {
        xmlFreeParserInputBuffer((*reader).input);
    }
    if !((*reader).buffer).is_null() {
        xmlBufFree((*reader).buffer);
    }
    if !((*reader).entTab).is_null() {
        xmlFree.expect("non-null function pointer")((*reader).entTab as *mut std::ffi::c_void);
    }
    if !((*reader).dict).is_null() {
        xmlDictFree((*reader).dict);
    }
    xmlFree.expect("non-null function pointer")(reader as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2311:1"]
pub unsafe extern "C" fn xmlTextReaderClose(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*reader).node = NULL as xmlNodePtr;
    (*reader).curnode = NULL as xmlNodePtr;
    (*reader).mode = XML_TEXTREADER_MODE_CLOSED as std::ffi::c_int;
    if !((*reader).ctxt).is_null() {
        xmlStopParser((*reader).ctxt);
        if !((*(*reader).ctxt).myDoc).is_null() {
            if (*reader).preserve == 0 as std::ffi::c_int {
                xmlTextReaderFreeDoc(reader, (*(*reader).ctxt).myDoc);
            }
            (*(*reader).ctxt).myDoc = NULL as xmlDocPtr;
        }
    }
    if !((*reader).input).is_null() && (*reader).allocs & XML_TEXTREADER_INPUT != 0 {
        xmlFreeParserInputBuffer((*reader).input);
        (*reader).allocs -= XML_TEXTREADER_INPUT;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2344:1"]
pub unsafe extern "C" fn xmlTextReaderGetAttributeNo(
    mut reader: xmlTextReaderPtr,
    mut no: std::ffi::c_int,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut i: std::ffi::c_int = 0;
    let mut cur: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if reader.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        return 0 as *mut xmlChar;
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    ns = (*(*reader).node).nsDef as xmlNsPtr;
    i = 0 as std::ffi::c_int;
    while i < no && !ns.is_null() {
        ns = (*ns).next as xmlNsPtr;
        i += 1;
    }
    if !ns.is_null() {
        return xmlStrdup((*ns).href);
    }
    cur = (*(*reader).node).properties as xmlAttrPtr;
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    while i < no {
        cur = (*cur).next as xmlAttrPtr;
        if cur.is_null() {
            return 0 as *mut xmlChar;
        }
        i += 1;
    }
    ret = xmlNodeListGetString(
        (*(*reader).node).doc as xmlDocPtr,
        (*cur).children,
        1 as std::ffi::c_int,
    );
    if ret.is_null() {
        return xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2393:1"]
pub unsafe extern "C" fn xmlTextReaderGetAttribute(
    mut reader: xmlTextReaderPtr,
    mut name: *const xmlChar,
) -> *mut xmlChar {
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    let mut localname: *mut xmlChar = 0 as *mut xmlChar;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut ret: *mut xmlChar = NULL as *mut xmlChar;
    if reader.is_null() || name.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        return 0 as *mut xmlChar;
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    localname = xmlSplitQName2(name, &mut prefix);
    if localname.is_null() {
        if xmlStrEqual(
            name,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            ns = (*(*reader).node).nsDef as xmlNsPtr;
            while !ns.is_null() {
                if ((*ns).prefix).is_null() {
                    return xmlStrdup((*ns).href);
                }
                ns = (*ns).next as xmlNsPtr;
            }
            return NULL as *mut xmlChar;
        }
        return xmlGetNoNsProp((*reader).node as *const xmlNode, name);
    }
    if xmlStrEqual(
        prefix,
        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        ns = (*(*reader).node).nsDef as xmlNsPtr;
        while !ns.is_null() {
            if !((*ns).prefix).is_null() && xmlStrEqual((*ns).prefix, localname) != 0 {
                ret = xmlStrdup((*ns).href);
                break;
            } else {
                ns = (*ns).next as xmlNsPtr;
            }
        }
    } else {
        ns = xmlSearchNs((*(*reader).node).doc as xmlDocPtr, (*reader).node, prefix);
        if !ns.is_null() {
            ret = xmlGetNsProp((*reader).node as *const xmlNode, localname, (*ns).href);
        }
    }
    xmlFree.expect("non-null function pointer")(localname as *mut std::ffi::c_void);
    if !prefix.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2465:1"]
pub unsafe extern "C" fn xmlTextReaderGetAttributeNs(
    mut reader: xmlTextReaderPtr,
    mut localName: *const xmlChar,
    mut namespaceURI: *const xmlChar,
) -> *mut xmlChar {
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if reader.is_null() || localName.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        return 0 as *mut xmlChar;
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    if xmlStrEqual(
        namespaceURI,
        b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        if xmlStrEqual(
            localName,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
        {
            prefix = localName as *mut xmlChar;
        }
        ns = (*(*reader).node).nsDef as xmlNsPtr;
        while !ns.is_null() {
            if prefix.is_null() && ((*ns).prefix).is_null()
                || !((*ns).prefix).is_null() && xmlStrEqual((*ns).prefix, localName) != 0
            {
                return xmlStrdup((*ns).href);
            }
            ns = (*ns).next as xmlNsPtr;
        }
        return NULL as *mut xmlChar;
    }
    return xmlGetNsProp((*reader).node as *const xmlNode, localName, namespaceURI);
}
#[no_mangle]
#[c2rust::src_loc = "2515:1"]
pub unsafe extern "C" fn xmlTextReaderGetRemainder(
    mut reader: xmlTextReaderPtr,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = NULL as xmlParserInputBufferPtr;
    if reader.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    if ((*reader).node).is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    (*reader).node = NULL as xmlNodePtr;
    (*reader).curnode = NULL as xmlNodePtr;
    (*reader).mode = XML_TEXTREADER_MODE_EOF as std::ffi::c_int;
    if !((*reader).ctxt).is_null() {
        xmlStopParser((*reader).ctxt);
        if !((*(*reader).ctxt).myDoc).is_null() {
            if (*reader).preserve == 0 as std::ffi::c_int {
                xmlTextReaderFreeDoc(reader, (*(*reader).ctxt).myDoc);
            }
            (*(*reader).ctxt).myDoc = NULL as xmlDocPtr;
        }
    }
    if (*reader).allocs & XML_TEXTREADER_INPUT != 0 {
        ret = (*reader).input;
        (*reader).input = NULL as xmlParserInputBufferPtr;
        (*reader).allocs -= XML_TEXTREADER_INPUT;
    } else {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"xmlreader.c\0" as *const u8 as *const std::ffi::c_char,
            2546 as std::ffi::c_int,
        );
        return 0 as xmlParserInputBufferPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2563:1"]
pub unsafe extern "C" fn xmlTextReaderLookupNamespace(
    mut reader: xmlTextReaderPtr,
    mut prefix: *const xmlChar,
) -> *mut xmlChar {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if reader.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    ns = xmlSearchNs((*(*reader).node).doc as xmlDocPtr, (*reader).node, prefix);
    if ns.is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlStrdup((*ns).href);
}
#[no_mangle]
#[c2rust::src_loc = "2589:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToAttributeNo(
    mut reader: xmlTextReaderPtr,
    mut no: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut cur: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    (*reader).curnode = NULL as xmlNodePtr;
    ns = (*(*reader).node).nsDef as xmlNsPtr;
    i = 0 as std::ffi::c_int;
    while i < no && !ns.is_null() {
        ns = (*ns).next as xmlNsPtr;
        i += 1;
    }
    if !ns.is_null() {
        (*reader).curnode = ns as xmlNodePtr;
        return 1 as std::ffi::c_int;
    }
    cur = (*(*reader).node).properties as xmlAttrPtr;
    if cur.is_null() {
        return 0 as std::ffi::c_int;
    }
    while i < no {
        cur = (*cur).next as xmlAttrPtr;
        if cur.is_null() {
            return 0 as std::ffi::c_int;
        }
        i += 1;
    }
    (*reader).curnode = cur as xmlNodePtr;
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2638:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToAttribute(
    mut reader: xmlTextReaderPtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    let mut localname: *mut xmlChar = 0 as *mut xmlChar;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    if reader.is_null() || name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    localname = xmlSplitQName2(name, &mut prefix);
    if localname.is_null() {
        if xmlStrEqual(
            name,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            ns = (*(*reader).node).nsDef as xmlNsPtr;
            while !ns.is_null() {
                if ((*ns).prefix).is_null() {
                    (*reader).curnode = ns as xmlNodePtr;
                    return 1 as std::ffi::c_int;
                }
                ns = (*ns).next as xmlNsPtr;
            }
            return 0 as std::ffi::c_int;
        }
        prop = (*(*reader).node).properties as xmlAttrPtr;
        while !prop.is_null() {
            if xmlStrEqual((*prop).name, name) != 0
                && (((*prop).ns).is_null() || ((*(*prop).ns).prefix).is_null())
            {
                (*reader).curnode = prop as xmlNodePtr;
                return 1 as std::ffi::c_int;
            }
            prop = (*prop).next as xmlAttrPtr;
        }
        return 0 as std::ffi::c_int;
    }
    if xmlStrEqual(
        prefix,
        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        ns = (*(*reader).node).nsDef as xmlNsPtr;
        loop {
            if ns.is_null() {
                current_block = 11583909011757562526;
                break;
            }
            if !((*ns).prefix).is_null() && xmlStrEqual((*ns).prefix, localname) != 0 {
                (*reader).curnode = ns as xmlNodePtr;
                current_block = 13513768038646174358;
                break;
            } else {
                ns = (*ns).next as xmlNsPtr;
            }
        }
    } else {
        prop = (*(*reader).node).properties as xmlAttrPtr;
        loop {
            if prop.is_null() {
                current_block = 11583909011757562526;
                break;
            }
            if xmlStrEqual((*prop).name, localname) != 0
                && !((*prop).ns).is_null()
                && xmlStrEqual((*(*prop).ns).prefix, prefix) != 0
            {
                (*reader).curnode = prop as xmlNodePtr;
                current_block = 13513768038646174358;
                break;
            } else {
                prop = (*prop).next as xmlAttrPtr;
            }
        }
    }
    match current_block {
        13513768038646174358 => {
            if !localname.is_null() {
                xmlFree.expect("non-null function pointer")(localname as *mut std::ffi::c_void);
            }
            if !prefix.is_null() {
                xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
            }
            return 1 as std::ffi::c_int;
        }
        _ => {
            if !localname.is_null() {
                xmlFree.expect("non-null function pointer")(localname as *mut std::ffi::c_void);
            }
            if !prefix.is_null() {
                xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
            }
            return 0 as std::ffi::c_int;
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "2742:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToAttributeNs(
    mut reader: xmlTextReaderPtr,
    mut localName: *const xmlChar,
    mut namespaceURI: *const xmlChar,
) -> std::ffi::c_int {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    if reader.is_null() || localName.is_null() || namespaceURI.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    node = (*reader).node;
    if xmlStrEqual(
        namespaceURI,
        b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        if xmlStrEqual(
            localName,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
        {
            prefix = localName as *mut xmlChar;
        }
        ns = (*(*reader).node).nsDef as xmlNsPtr;
        while !ns.is_null() {
            if prefix.is_null() && ((*ns).prefix).is_null()
                || !((*ns).prefix).is_null() && xmlStrEqual((*ns).prefix, localName) != 0
            {
                (*reader).curnode = ns as xmlNodePtr;
                return 1 as std::ffi::c_int;
            }
            ns = (*ns).next as xmlNsPtr;
        }
        return 0 as std::ffi::c_int;
    }
    prop = (*node).properties as xmlAttrPtr;
    while !prop.is_null() {
        if xmlStrEqual((*prop).name, localName) != 0
            && (!((*prop).ns).is_null() && xmlStrEqual((*(*prop).ns).href, namespaceURI) != 0)
        {
            (*reader).curnode = prop as xmlNodePtr;
            return 1 as std::ffi::c_int;
        }
        prop = (*prop).next as xmlAttrPtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2801:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToFirstAttribute(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if !((*(*reader).node).nsDef).is_null() {
        (*reader).curnode = (*(*reader).node).nsDef as xmlNodePtr;
        return 1 as std::ffi::c_int;
    }
    if !((*(*reader).node).properties).is_null() {
        (*reader).curnode = (*(*reader).node).properties as xmlNodePtr;
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2830:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToNextAttribute(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if ((*reader).curnode).is_null() {
        return xmlTextReaderMoveToFirstAttribute(reader);
    }
    if (*(*reader).curnode).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = (*reader).curnode as xmlNsPtr;
        if !((*ns).next).is_null() {
            (*reader).curnode = (*ns).next as xmlNodePtr;
            return 1 as std::ffi::c_int;
        }
        if !((*(*reader).node).properties).is_null() {
            (*reader).curnode = (*(*reader).node).properties as xmlNodePtr;
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    } else if (*(*reader).curnode).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*(*reader).curnode).next).is_null()
    {
        (*reader).curnode = (*(*reader).curnode).next as xmlNodePtr;
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2869:1"]
pub unsafe extern "C" fn xmlTextReaderMoveToElement(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        (*reader).curnode = NULL as xmlNodePtr;
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2894:1"]
pub unsafe extern "C" fn xmlTextReaderReadAttributeValue(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).curnode).is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*(*reader).curnode).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*(*reader).curnode).children).is_null() {
            return 0 as std::ffi::c_int;
        }
        (*reader).curnode = (*(*reader).curnode).children as xmlNodePtr;
    } else if (*(*reader).curnode).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = (*reader).curnode as xmlNsPtr;
        if ((*reader).faketext).is_null() {
            (*reader).faketext = xmlNewDocText((*(*reader).node).doc, (*ns).href);
        } else {
            if !((*(*reader).faketext).content).is_null()
                && (*(*reader).faketext).content
                    != &mut (*(*reader).faketext).properties as *mut *mut _xmlAttr as *mut xmlChar
            {
                xmlFree.expect("non-null function pointer")(
                    (*(*reader).faketext).content as *mut std::ffi::c_void,
                );
            }
            (*(*reader).faketext).content = xmlStrdup((*ns).href);
        }
        (*reader).curnode = (*reader).faketext;
    } else {
        if ((*(*reader).curnode).next).is_null() {
            return 0 as std::ffi::c_int;
        }
        (*reader).curnode = (*(*reader).curnode).next as xmlNodePtr;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2937:1"]
pub unsafe extern "C" fn xmlTextReaderConstEncoding(
    mut reader: xmlTextReaderPtr,
) -> *const xmlChar {
    let mut doc: xmlDocPtr = NULL as xmlDocPtr;
    if reader.is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).doc).is_null() {
        doc = (*reader).doc;
    } else if !((*reader).ctxt).is_null() {
        doc = (*(*reader).ctxt).myDoc;
    }
    if doc.is_null() {
        return 0 as *const xmlChar;
    }
    if ((*doc).encoding).is_null() {
        return 0 as *const xmlChar;
    } else {
        return xmlDictLookup((*reader).dict, (*doc).encoding, -(1 as std::ffi::c_int));
    };
}
#[no_mangle]
#[c2rust::src_loc = "2969:1"]
pub unsafe extern "C" fn xmlTextReaderAttributeCount(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int
        || (*reader).state as std::ffi::c_int == XML_TEXTREADER_BACKTRACK as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    ret = 0 as std::ffi::c_int;
    attr = (*node).properties as xmlAttrPtr;
    while !attr.is_null() {
        ret += 1;
        attr = (*attr).next as xmlAttrPtr;
    }
    ns = (*node).nsDef as xmlNsPtr;
    while !ns.is_null() {
        ret += 1;
        ns = (*ns).next as xmlNsPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3015:1"]
pub unsafe extern "C" fn xmlTextReaderNodeType(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return XML_READER_TYPE_NONE as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int
                || (*reader).state as std::ffi::c_int == XML_TEXTREADER_BACKTRACK as std::ffi::c_int
            {
                return XML_READER_TYPE_END_ELEMENT as std::ffi::c_int;
            }
            return XML_READER_TYPE_ELEMENT as std::ffi::c_int;
        }
        18 | 2 => return XML_READER_TYPE_ATTRIBUTE as std::ffi::c_int,
        3 => {
            if xmlIsBlankNode((*reader).node as *const xmlNode) != 0 {
                if xmlNodeGetSpacePreserve((*reader).node as *const xmlNode) != 0 {
                    return XML_READER_TYPE_SIGNIFICANT_WHITESPACE as std::ffi::c_int;
                } else {
                    return XML_READER_TYPE_WHITESPACE as std::ffi::c_int;
                }
            } else {
                return XML_READER_TYPE_TEXT as std::ffi::c_int;
            }
        }
        4 => return XML_READER_TYPE_CDATA as std::ffi::c_int,
        5 => return XML_READER_TYPE_ENTITY_REFERENCE as std::ffi::c_int,
        6 => return XML_READER_TYPE_ENTITY as std::ffi::c_int,
        7 => return XML_READER_TYPE_PROCESSING_INSTRUCTION as std::ffi::c_int,
        8 => return XML_READER_TYPE_COMMENT as std::ffi::c_int,
        9 | 13 | 21 => return XML_READER_TYPE_DOCUMENT as std::ffi::c_int,
        11 => return XML_READER_TYPE_DOCUMENT_FRAGMENT as std::ffi::c_int,
        12 => return XML_READER_TYPE_NOTATION as std::ffi::c_int,
        10 | 14 => return XML_READER_TYPE_DOCUMENT_TYPE as std::ffi::c_int,
        15 | 16 | 17 | 19 | 20 => return XML_READER_TYPE_NONE as std::ffi::c_int,
        _ => {}
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "3087:1"]
pub unsafe extern "C" fn xmlTextReaderIsEmptyElement(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() || ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*(*reader).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*(*reader).node).children).is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*reader).state as std::ffi::c_int == XML_TEXTREADER_END as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).doc).is_null() {
        return 1 as std::ffi::c_int;
    }
    if (*reader).in_xinclude > 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return ((*(*reader).node).extra as std::ffi::c_int & NODE_IS_EMPTY != 0 as std::ffi::c_int)
        as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3117:1"]
pub unsafe extern "C" fn xmlTextReaderLocalName(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = node as xmlNsPtr;
        if ((*ns).prefix).is_null() {
            return xmlStrdup(b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        } else {
            return xmlStrdup((*ns).prefix);
        }
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlTextReaderName(reader);
    }
    return xmlStrdup((*node).name);
}
#[no_mangle]
#[c2rust::src_loc = "3148:1"]
pub unsafe extern "C" fn xmlTextReaderConstLocalName(
    mut reader: xmlTextReaderPtr,
) -> *const xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = node as xmlNsPtr;
        if ((*ns).prefix).is_null() {
            return xmlDictLookup(
                (*reader).dict,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        } else {
            return (*ns).prefix;
        }
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlTextReaderConstName(reader);
    }
    return (*node).name;
}
#[no_mangle]
#[c2rust::src_loc = "3179:1"]
pub unsafe extern "C" fn xmlTextReaderName(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 2 => {
            if ((*node).ns).is_null() || ((*(*node).ns).prefix).is_null() {
                return xmlStrdup((*node).name);
            }
            ret = xmlStrdup((*(*node).ns).prefix);
            ret = xmlStrcat(
                ret,
                b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            ret = xmlStrcat(ret, (*node).name);
            return ret;
        }
        3 => {
            return xmlStrdup(b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
        }
        4 => {
            return xmlStrdup(
                b"#cdata-section\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        6 | 5 => return xmlStrdup((*node).name),
        7 => return xmlStrdup((*node).name),
        8 => {
            return xmlStrdup(
                b"#comment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        9 | 13 | 21 => {
            return xmlStrdup(
                b"#document\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        11 => {
            return xmlStrdup(
                b"#document-fragment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        12 => return xmlStrdup((*node).name),
        10 | 14 => return xmlStrdup((*node).name),
        18 => {
            let mut ns: xmlNsPtr = node as xmlNsPtr;
            ret = xmlStrdup(b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            if ((*ns).prefix).is_null() {
                return ret;
            }
            ret = xmlStrcat(
                ret,
                b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            ret = xmlStrcat(ret, (*ns).prefix);
            return ret;
        }
        15 | 16 | 17 | 19 | 20 => return 0 as *mut xmlChar,
        _ => {}
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3255:1"]
pub unsafe extern "C" fn xmlTextReaderConstName(mut reader: xmlTextReaderPtr) -> *const xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 2 => {
            if ((*node).ns).is_null() || ((*(*node).ns).prefix).is_null() {
                return (*node).name;
            }
            return xmlDictQLookup((*reader).dict, (*(*node).ns).prefix, (*node).name);
        }
        3 => {
            return xmlDictLookup(
                (*reader).dict,
                b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        }
        4 => {
            return xmlDictLookup(
                (*reader).dict,
                b"#cdata-section\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        }
        6 | 5 => {
            return xmlDictLookup((*reader).dict, (*node).name, -(1 as std::ffi::c_int));
        }
        7 => return xmlDictLookup((*reader).dict, (*node).name, -(1 as std::ffi::c_int)),
        8 => {
            return xmlDictLookup(
                (*reader).dict,
                b"#comment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        }
        9 | 13 | 21 => {
            return xmlDictLookup(
                (*reader).dict,
                b"#document\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        }
        11 => {
            return xmlDictLookup(
                (*reader).dict,
                b"#document-fragment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                -(1 as std::ffi::c_int),
            );
        }
        12 => return xmlDictLookup((*reader).dict, (*node).name, -(1 as std::ffi::c_int)),
        10 | 14 => {
            return xmlDictLookup((*reader).dict, (*node).name, -(1 as std::ffi::c_int));
        }
        18 => {
            let mut ns: xmlNsPtr = node as xmlNsPtr;
            if ((*ns).prefix).is_null() {
                return xmlDictLookup(
                    (*reader).dict,
                    b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    -(1 as std::ffi::c_int),
                );
            }
            return xmlDictQLookup(
                (*reader).dict,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                (*ns).prefix,
            );
        }
        15 | 16 | 17 | 19 | 20 => return 0 as *const xmlChar,
        _ => {}
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3323:1"]
pub unsafe extern "C" fn xmlTextReaderPrefix(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = node as xmlNsPtr;
        if ((*ns).prefix).is_null() {
            return 0 as *mut xmlChar;
        }
        return xmlStrdup(b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
        return xmlStrdup((*(*node).ns).prefix);
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3355:1"]
pub unsafe extern "C" fn xmlTextReaderConstPrefix(mut reader: xmlTextReaderPtr) -> *const xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = node as xmlNsPtr;
        if ((*ns).prefix).is_null() {
            return 0 as *const xmlChar;
        }
        return xmlDictLookup(
            (*reader).dict,
            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            -(1 as std::ffi::c_int),
        );
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *const xmlChar;
    }
    if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
        return xmlDictLookup(
            (*reader).dict,
            (*(*node).ns).prefix,
            -(1 as std::ffi::c_int),
        );
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3387:1"]
pub unsafe extern "C" fn xmlTextReaderNamespaceUri(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlStrdup(
            b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        );
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    if !((*node).ns).is_null() {
        return xmlStrdup((*(*node).ns).href);
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3415:1"]
pub unsafe extern "C" fn xmlTextReaderConstNamespaceUri(
    mut reader: xmlTextReaderPtr,
) -> *const xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlDictLookup(
            (*reader).dict,
            b"http://www.w3.org/2000/xmlns/\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
            -(1 as std::ffi::c_int),
        );
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *const xmlChar;
    }
    if !((*node).ns).is_null() {
        return xmlDictLookup((*reader).dict, (*(*node).ns).href, -(1 as std::ffi::c_int));
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3443:1"]
pub unsafe extern "C" fn xmlTextReaderBaseUri(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlNodeGetBase(NULL as *const xmlDoc, (*reader).node as *const xmlNode);
}
#[no_mangle]
#[c2rust::src_loc = "3459:1"]
pub unsafe extern "C" fn xmlTextReaderConstBaseUri(mut reader: xmlTextReaderPtr) -> *const xmlChar {
    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if reader.is_null() || ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    tmp = xmlNodeGetBase(NULL as *const xmlDoc, (*reader).node as *const xmlNode);
    if tmp.is_null() {
        return 0 as *const xmlChar;
    }
    ret = xmlDictLookup((*reader).dict, tmp, -(1 as std::ffi::c_int));
    xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3482:1"]
pub unsafe extern "C" fn xmlTextReaderDepth(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        if (*(*reader).curnode).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*(*reader).curnode).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return (*reader).depth + 1 as std::ffi::c_int;
        }
        return (*reader).depth + 2 as std::ffi::c_int;
    }
    return (*reader).depth;
}
#[no_mangle]
#[c2rust::src_loc = "3506:1"]
pub unsafe extern "C" fn xmlTextReaderHasAttributes(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (!((*node).properties).is_null() || !((*node).nsDef).is_null())
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3533:1"]
pub unsafe extern "C" fn xmlTextReaderHasValue(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return 0 as std::ffi::c_int;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        2 | 3 | 4 | 7 | 8 | 18 => return 1 as std::ffi::c_int,
        _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3568:1"]
pub unsafe extern "C" fn xmlTextReaderValue(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        18 => return xmlStrdup((*(node as xmlNsPtr)).href),
        2 => {
            let mut attr: xmlAttrPtr = node as xmlAttrPtr;
            if !((*attr).parent).is_null() {
                return xmlNodeListGetString(
                    (*(*attr).parent).doc as xmlDocPtr,
                    (*attr).children,
                    1 as std::ffi::c_int,
                );
            } else {
                return xmlNodeListGetString(
                    NULL as xmlDocPtr,
                    (*attr).children,
                    1 as std::ffi::c_int,
                );
            }
        }
        3 | 4 | 7 | 8 => {
            if !((*node).content).is_null() {
                return xmlStrdup((*node).content);
            }
        }
        _ => {}
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3614:1"]
pub unsafe extern "C" fn xmlTextReaderConstValue(mut reader: xmlTextReaderPtr) -> *const xmlChar {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return 0 as *const xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    match (*node).type_0 as std::ffi::c_uint {
        18 => return (*(node as xmlNsPtr)).href,
        2 => {
            let mut attr: xmlAttrPtr = node as xmlAttrPtr;
            let mut ret: *const xmlChar = 0 as *const xmlChar;
            if !((*attr).children).is_null()
                && (*(*attr).children).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                && ((*(*attr).children).next).is_null()
            {
                return (*(*attr).children).content;
            } else {
                if ((*reader).buffer).is_null() {
                    (*reader).buffer = xmlBufCreateSize(100 as size_t);
                    if ((*reader).buffer).is_null() {
                        (*__xmlGenericError()).expect("non-null function pointer")(
                            *__xmlGenericErrorContext(),
                            b"xmlTextReaderSetup : malloc failed\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        return 0 as *const xmlChar;
                    }
                    xmlBufSetAllocationScheme((*reader).buffer, XML_BUFFER_ALLOC_BOUNDED);
                } else {
                    xmlBufEmpty((*reader).buffer);
                }
                xmlBufGetNodeContent((*reader).buffer, node as *const xmlNode);
                ret = xmlBufContent((*reader).buffer as *const xmlBuf);
                if ret.is_null() {
                    xmlBufFree((*reader).buffer);
                    (*reader).buffer = xmlBufCreateSize(100 as size_t);
                    xmlBufSetAllocationScheme((*reader).buffer, XML_BUFFER_ALLOC_BOUNDED);
                    ret = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
                }
                return ret;
            }
        }
        3 | 4 | 7 | 8 => return (*node).content,
        _ => {}
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3683:1"]
pub unsafe extern "C" fn xmlTextReaderIsDefault(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3698:1"]
pub unsafe extern "C" fn xmlTextReaderQuoteChar(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return '"' as i32;
}
#[no_mangle]
#[c2rust::src_loc = "3715:1"]
pub unsafe extern "C" fn xmlTextReaderXmlLang(mut reader: xmlTextReaderPtr) -> *mut xmlChar {
    if reader.is_null() {
        return 0 as *mut xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlNodeGetLang((*reader).node as *const xmlNode);
}
#[no_mangle]
#[c2rust::src_loc = "3732:1"]
pub unsafe extern "C" fn xmlTextReaderConstXmlLang(mut reader: xmlTextReaderPtr) -> *const xmlChar {
    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if reader.is_null() {
        return 0 as *const xmlChar;
    }
    if ((*reader).node).is_null() {
        return 0 as *const xmlChar;
    }
    tmp = xmlNodeGetLang((*reader).node as *const xmlNode);
    if tmp.is_null() {
        return 0 as *const xmlChar;
    }
    ret = xmlDictLookup((*reader).dict, tmp, -(1 as std::ffi::c_int));
    xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3760:1"]
pub unsafe extern "C" fn xmlTextReaderConstString(
    mut reader: xmlTextReaderPtr,
    mut str: *const xmlChar,
) -> *const xmlChar {
    if reader.is_null() {
        return 0 as *const xmlChar;
    }
    return xmlDictLookup((*reader).dict, str, -(1 as std::ffi::c_int));
}
#[no_mangle]
#[c2rust::src_loc = "3779:1"]
pub unsafe extern "C" fn xmlTextReaderNormalization(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3804:1"]
pub unsafe extern "C" fn xmlTextReaderSetParserProp(
    mut reader: xmlTextReaderPtr,
    mut prop: std::ffi::c_int,
    mut value: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut p: xmlParserProperties = prop as xmlParserProperties;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    if reader.is_null() || ((*reader).ctxt).is_null() {
        return -(1 as std::ffi::c_int);
    }
    ctxt = (*reader).ctxt;
    match p as std::ffi::c_uint {
        1 => {
            if value != 0 as std::ffi::c_int {
                if (*ctxt).loadsubset == 0 as std::ffi::c_int {
                    if (*reader).mode != XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int {
                        return -(1 as std::ffi::c_int);
                    }
                    (*ctxt).loadsubset = XML_DETECT_IDS;
                }
            } else {
                (*ctxt).loadsubset = 0 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        2 => {
            if value != 0 as std::ffi::c_int {
                (*ctxt).loadsubset |= XML_COMPLETE_ATTRS;
            } else if (*ctxt).loadsubset & XML_COMPLETE_ATTRS != 0 {
                (*ctxt).loadsubset -= XML_COMPLETE_ATTRS;
            }
            return 0 as std::ffi::c_int;
        }
        3 => {
            if value != 0 as std::ffi::c_int {
                (*ctxt).validate = 1 as std::ffi::c_int;
                (*reader).validate = XML_TEXTREADER_VALIDATE_DTD;
            } else {
                (*ctxt).validate = 0 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        4 => {
            if value != 0 as std::ffi::c_int {
                (*ctxt).replaceEntities = 1 as std::ffi::c_int;
            } else {
                (*ctxt).replaceEntities = 0 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        _ => {}
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "3861:1"]
pub unsafe extern "C" fn xmlTextReaderGetParserProp(
    mut reader: xmlTextReaderPtr,
    mut prop: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut p: xmlParserProperties = prop as xmlParserProperties;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    if reader.is_null() || ((*reader).ctxt).is_null() {
        return -(1 as std::ffi::c_int);
    }
    ctxt = (*reader).ctxt;
    match p as std::ffi::c_uint {
        1 => {
            if (*ctxt).loadsubset != 0 as std::ffi::c_int
                || (*ctxt).validate != 0 as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        2 => {
            if (*ctxt).loadsubset & XML_COMPLETE_ATTRS != 0 {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        3 => return (*reader).validate as std::ffi::c_int,
        4 => return (*ctxt).replaceEntities,
        _ => {}
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "3896:1"]
pub unsafe extern "C" fn xmlTextReaderGetParserLineNumber(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() || ((*reader).ctxt).is_null() || ((*(*reader).ctxt).input).is_null() {
        return 0 as std::ffi::c_int;
    }
    return (*(*(*reader).ctxt).input).line;
}
#[no_mangle]
#[c2rust::src_loc = "3914:1"]
pub unsafe extern "C" fn xmlTextReaderGetParserColumnNumber(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    if reader.is_null() || ((*reader).ctxt).is_null() || ((*(*reader).ctxt).input).is_null() {
        return 0 as std::ffi::c_int;
    }
    return (*(*(*reader).ctxt).input).col;
}
#[no_mangle]
#[c2rust::src_loc = "3934:1"]
pub unsafe extern "C" fn xmlTextReaderCurrentNode(mut reader: xmlTextReaderPtr) -> xmlNodePtr {
    if reader.is_null() {
        return 0 as xmlNodePtr;
    }
    if !((*reader).curnode).is_null() {
        return (*reader).curnode;
    }
    return (*reader).node;
}
#[no_mangle]
#[c2rust::src_loc = "3954:1"]
pub unsafe extern "C" fn xmlTextReaderPreserve(mut reader: xmlTextReaderPtr) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return 0 as xmlNodePtr;
    }
    if !((*reader).curnode).is_null() {
        cur = (*reader).curnode;
    } else {
        cur = (*reader).node;
    }
    if cur.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        (*cur).extra = ((*cur).extra as std::ffi::c_int | NODE_IS_PRESERVED) as std::ffi::c_ushort;
        (*cur).extra = ((*cur).extra as std::ffi::c_int | NODE_IS_SPRESERVED) as std::ffi::c_ushort;
    }
    (*reader).preserves += 1;
    parent = (*cur).parent as xmlNodePtr;
    while !parent.is_null() {
        if (*parent).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            (*parent).extra =
                ((*parent).extra as std::ffi::c_int | NODE_IS_PRESERVED) as std::ffi::c_ushort;
        }
        parent = (*parent).parent as xmlNodePtr;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "3996:1"]
pub unsafe extern "C" fn xmlTextReaderPreservePattern(
    mut reader: xmlTextReaderPtr,
    mut pattern: *const xmlChar,
    mut namespaces: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut comp: xmlPatternPtr = 0 as *mut xmlPattern;
    if reader.is_null() || pattern.is_null() {
        return -(1 as std::ffi::c_int);
    }
    comp = xmlPatterncompile(
        pattern,
        (*reader).dict as *mut xmlDict,
        0 as std::ffi::c_int,
        namespaces,
    );
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*reader).patternMax <= 0 as std::ffi::c_int {
        (*reader).patternMax = 4 as std::ffi::c_int;
        (*reader).patternTab = xmlMalloc.expect("non-null function pointer")(
            ((*reader).patternMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlPatternPtr>() as size_t),
        ) as *mut xmlPatternPtr;
        if ((*reader).patternTab).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlMalloc failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if (*reader).patternNr >= (*reader).patternMax {
        let mut tmp: *mut xmlPatternPtr = 0 as *mut xmlPatternPtr;
        (*reader).patternMax *= 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*reader).patternTab as *mut std::ffi::c_void,
            ((*reader).patternMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlPatternPtr>() as size_t),
        ) as *mut xmlPatternPtr;
        if tmp.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlRealloc failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            (*reader).patternMax /= 2 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        (*reader).patternTab = tmp;
    }
    let ref mut fresh3 = *((*reader).patternTab).offset((*reader).patternNr as isize);
    *fresh3 = comp;
    let fresh4 = (*reader).patternNr;
    (*reader).patternNr = (*reader).patternNr + 1;
    return fresh4;
}
#[no_mangle]
#[c2rust::src_loc = "4048:1"]
pub unsafe extern "C" fn xmlTextReaderCurrentDoc(mut reader: xmlTextReaderPtr) -> xmlDocPtr {
    if reader.is_null() {
        return 0 as xmlDocPtr;
    }
    if !((*reader).doc).is_null() {
        return (*reader).doc;
    }
    if ((*reader).ctxt).is_null() || ((*(*reader).ctxt).myDoc).is_null() {
        return 0 as xmlDocPtr;
    }
    (*reader).preserve = 1 as std::ffi::c_int;
    return (*(*reader).ctxt).myDoc;
}
#[c2rust::src_loc = "4076:1"]
unsafe extern "C" fn xmlTextReaderValidityErrorRelay(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut reader: xmlTextReaderPtr = ctx as xmlTextReaderPtr;
    let mut str: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    str = xmlTextReaderBuildMessage(msg, ap.as_va_list());
    if ((*reader).errorFunc).is_none() {
        xmlTextReaderValidityError(ctx, b"%s\0" as *const u8 as *const std::ffi::c_char, str);
    } else {
        ((*reader).errorFunc).expect("non-null function pointer")(
            (*reader).errorFuncArg,
            str,
            XML_PARSER_SEVERITY_VALIDITY_ERROR,
            NULL as xmlTextReaderLocatorPtr,
        );
    }
    if !str.is_null() {
        xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "4099:1"]
unsafe extern "C" fn xmlTextReaderValidityWarningRelay(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut reader: xmlTextReaderPtr = ctx as xmlTextReaderPtr;
    let mut str: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    str = xmlTextReaderBuildMessage(msg, ap.as_va_list());
    if ((*reader).errorFunc).is_none() {
        xmlTextReaderValidityWarning(ctx, b"%s\0" as *const u8 as *const std::ffi::c_char, str);
    } else {
        ((*reader).errorFunc).expect("non-null function pointer")(
            (*reader).errorFuncArg,
            str,
            XML_PARSER_SEVERITY_VALIDITY_WARNING,
            NULL as xmlTextReaderLocatorPtr,
        );
    }
    if !str.is_null() {
        xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "4125:1"]
unsafe extern "C" fn xmlTextReaderValidityStructuredRelay(
    mut userData: *mut std::ffi::c_void,
    mut error: xmlErrorPtr,
) {
    let mut reader: xmlTextReaderPtr = userData as xmlTextReaderPtr;
    if ((*reader).sErrorFunc).is_some() {
        ((*reader).sErrorFunc).expect("non-null function pointer")((*reader).errorFuncArg, error);
    } else {
        xmlTextReaderStructuredError(reader as *mut std::ffi::c_void, error);
    };
}
#[no_mangle]
#[c2rust::src_loc = "4150:1"]
pub unsafe extern "C" fn xmlTextReaderRelaxNGSetSchema(
    mut reader: xmlTextReaderPtr,
    mut schema: xmlRelaxNGPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if schema.is_null() {
        if !((*reader).rngSchemas).is_null() {
            xmlRelaxNGFree((*reader).rngSchemas);
            (*reader).rngSchemas = NULL as xmlRelaxNGPtr;
        }
        if !((*reader).rngValidCtxt).is_null() {
            if (*reader).rngPreserveCtxt == 0 {
                xmlRelaxNGFreeValidCtxt((*reader).rngValidCtxt);
            }
            (*reader).rngValidCtxt = NULL as xmlRelaxNGValidCtxtPtr;
        }
        (*reader).rngPreserveCtxt = 0 as std::ffi::c_int;
        return 0 as std::ffi::c_int;
    }
    if (*reader).mode != XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).rngSchemas).is_null() {
        xmlRelaxNGFree((*reader).rngSchemas);
        (*reader).rngSchemas = NULL as xmlRelaxNGPtr;
    }
    if !((*reader).rngValidCtxt).is_null() {
        if (*reader).rngPreserveCtxt == 0 {
            xmlRelaxNGFreeValidCtxt((*reader).rngValidCtxt);
        }
        (*reader).rngValidCtxt = NULL as xmlRelaxNGValidCtxtPtr;
    }
    (*reader).rngPreserveCtxt = 0 as std::ffi::c_int;
    (*reader).rngValidCtxt = xmlRelaxNGNewValidCtxt(schema);
    if ((*reader).rngValidCtxt).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).errorFunc).is_some() {
        xmlRelaxNGSetValidErrors(
            (*reader).rngValidCtxt,
            Some(
                xmlTextReaderValidityErrorRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            Some(
                xmlTextReaderValidityWarningRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    if ((*reader).sErrorFunc).is_some() {
        xmlRelaxNGSetValidStructuredErrors(
            (*reader).rngValidCtxt,
            Some(
                xmlTextReaderValidityStructuredRelay
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    (*reader).rngValidErrors = 0 as std::ffi::c_int;
    (*reader).rngFullNode = NULL as xmlNodePtr;
    (*reader).validate = XML_TEXTREADER_VALIDATE_RNG;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4210:1"]
unsafe extern "C" fn xmlTextReaderLocator(
    mut ctx: *mut std::ffi::c_void,
    mut file: *mut *const std::ffi::c_char,
    mut line: *mut std::ffi::c_ulong,
) -> std::ffi::c_int {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    if ctx.is_null() || file.is_null() && line.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !file.is_null() {
        *file = NULL as *const std::ffi::c_char;
    }
    if !line.is_null() {
        *line = 0 as std::ffi::c_ulong;
    }
    reader = ctx as xmlTextReaderPtr;
    if !((*reader).ctxt).is_null() && !((*(*reader).ctxt).input).is_null() {
        if !file.is_null() {
            *file = (*(*(*reader).ctxt).input).filename;
        }
        if !line.is_null() {
            *line = (*(*(*reader).ctxt).input).line as std::ffi::c_ulong;
        }
        return 0 as std::ffi::c_int;
    }
    if !((*reader).node).is_null() {
        let mut res: std::ffi::c_long = 0;
        let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
        if !line.is_null() {
            res = xmlGetLineNo((*reader).node as *const xmlNode);
            if res > 0 as std::ffi::c_long {
                *line = res as std::ffi::c_ulong;
            } else {
                ret = -(1 as std::ffi::c_int);
            }
        }
        if !file.is_null() {
            let mut doc: xmlDocPtr = (*(*reader).node).doc as xmlDocPtr;
            if !doc.is_null() && !((*doc).URL).is_null() {
                *file = (*doc).URL as *const std::ffi::c_char;
            } else {
                ret = -(1 as std::ffi::c_int);
            }
        }
        return ret;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "4267:1"]
pub unsafe extern "C" fn xmlTextReaderSetSchema(
    mut reader: xmlTextReaderPtr,
    mut schema: xmlSchemaPtr,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if schema.is_null() {
        if !((*reader).xsdPlug).is_null() {
            xmlSchemaSAXUnplug((*reader).xsdPlug);
            (*reader).xsdPlug = NULL as xmlSchemaSAXPlugPtr;
        }
        if !((*reader).xsdValidCtxt).is_null() {
            if (*reader).xsdPreserveCtxt == 0 {
                xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
            }
            (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
        }
        (*reader).xsdPreserveCtxt = 0 as std::ffi::c_int;
        if !((*reader).xsdSchemas).is_null() {
            xmlSchemaFree((*reader).xsdSchemas);
            (*reader).xsdSchemas = NULL as xmlSchemaPtr;
        }
        return 0 as std::ffi::c_int;
    }
    if (*reader).mode != XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).xsdPlug).is_null() {
        xmlSchemaSAXUnplug((*reader).xsdPlug);
        (*reader).xsdPlug = NULL as xmlSchemaSAXPlugPtr;
    }
    if !((*reader).xsdValidCtxt).is_null() {
        if (*reader).xsdPreserveCtxt == 0 {
            xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
        }
        (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
    }
    (*reader).xsdPreserveCtxt = 0 as std::ffi::c_int;
    if !((*reader).xsdSchemas).is_null() {
        xmlSchemaFree((*reader).xsdSchemas);
        (*reader).xsdSchemas = NULL as xmlSchemaPtr;
    }
    (*reader).xsdValidCtxt = xmlSchemaNewValidCtxt(schema);
    if ((*reader).xsdValidCtxt).is_null() {
        xmlSchemaFree((*reader).xsdSchemas);
        (*reader).xsdSchemas = NULL as xmlSchemaPtr;
        return -(1 as std::ffi::c_int);
    }
    (*reader).xsdPlug = xmlSchemaSAXPlug(
        (*reader).xsdValidCtxt,
        &mut (*(*reader).ctxt).sax,
        &mut (*(*reader).ctxt).userData,
    );
    if ((*reader).xsdPlug).is_null() {
        xmlSchemaFree((*reader).xsdSchemas);
        (*reader).xsdSchemas = NULL as xmlSchemaPtr;
        xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
        (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
        return -(1 as std::ffi::c_int);
    }
    xmlSchemaValidateSetLocator(
        (*reader).xsdValidCtxt,
        Some(
            xmlTextReaderLocator
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut *const std::ffi::c_char,
                    *mut std::ffi::c_ulong,
                ) -> std::ffi::c_int,
        ),
        reader as *mut std::ffi::c_void,
    );
    if ((*reader).errorFunc).is_some() {
        xmlSchemaSetValidErrors(
            (*reader).xsdValidCtxt,
            Some(
                xmlTextReaderValidityErrorRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            Some(
                xmlTextReaderValidityWarningRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    if ((*reader).sErrorFunc).is_some() {
        xmlSchemaSetValidStructuredErrors(
            (*reader).xsdValidCtxt,
            Some(
                xmlTextReaderValidityStructuredRelay
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    (*reader).xsdValidErrors = 0 as std::ffi::c_int;
    (*reader).validate = XML_TEXTREADER_VALIDATE_XSD;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4354:1"]
unsafe extern "C" fn xmlTextReaderRelaxNGValidateInternal(
    mut reader: xmlTextReaderPtr,
    mut rng: *const std::ffi::c_char,
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !rng.is_null() && !ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (!rng.is_null() || !ctxt.is_null())
        && ((*reader).mode != XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int
            || ((*reader).ctxt).is_null())
    {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).rngValidCtxt).is_null() {
        if (*reader).rngPreserveCtxt == 0 {
            xmlRelaxNGFreeValidCtxt((*reader).rngValidCtxt);
        }
        (*reader).rngValidCtxt = NULL as xmlRelaxNGValidCtxtPtr;
    }
    (*reader).rngPreserveCtxt = 0 as std::ffi::c_int;
    if !((*reader).rngSchemas).is_null() {
        xmlRelaxNGFree((*reader).rngSchemas);
        (*reader).rngSchemas = NULL as xmlRelaxNGPtr;
    }
    if rng.is_null() && ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if !rng.is_null() {
        let mut pctxt: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
        pctxt = xmlRelaxNGNewParserCtxt(rng);
        if ((*reader).errorFunc).is_some() {
            xmlRelaxNGSetParserErrors(
                pctxt,
                Some(
                    xmlTextReaderValidityErrorRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                Some(
                    xmlTextReaderValidityWarningRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        if ((*reader).sErrorFunc).is_some() {
            xmlRelaxNGSetValidStructuredErrors(
                (*reader).rngValidCtxt,
                Some(
                    xmlTextReaderValidityStructuredRelay
                        as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        (*reader).rngSchemas = xmlRelaxNGParse(pctxt);
        xmlRelaxNGFreeParserCtxt(pctxt);
        if ((*reader).rngSchemas).is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*reader).rngValidCtxt = xmlRelaxNGNewValidCtxt((*reader).rngSchemas);
        if ((*reader).rngValidCtxt).is_null() {
            xmlRelaxNGFree((*reader).rngSchemas);
            (*reader).rngSchemas = NULL as xmlRelaxNGPtr;
            return -(1 as std::ffi::c_int);
        }
    } else {
        (*reader).rngValidCtxt = ctxt;
        (*reader).rngPreserveCtxt = 1 as std::ffi::c_int;
    }
    if ((*reader).errorFunc).is_some() {
        xmlRelaxNGSetValidErrors(
            (*reader).rngValidCtxt,
            Some(
                xmlTextReaderValidityErrorRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            Some(
                xmlTextReaderValidityWarningRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    if ((*reader).sErrorFunc).is_some() {
        xmlRelaxNGSetValidStructuredErrors(
            (*reader).rngValidCtxt,
            Some(
                xmlTextReaderValidityStructuredRelay
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    (*reader).rngValidErrors = 0 as std::ffi::c_int;
    (*reader).rngFullNode = NULL as xmlNodePtr;
    (*reader).validate = XML_TEXTREADER_VALIDATE_RNG;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4457:1"]
unsafe extern "C" fn xmlTextReaderSchemaValidateInternal(
    mut reader: xmlTextReaderPtr,
    mut xsd: *const std::ffi::c_char,
    mut ctxt: xmlSchemaValidCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !xsd.is_null() && !ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (!xsd.is_null() || !ctxt.is_null())
        && ((*reader).mode != XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int
            || ((*reader).ctxt).is_null())
    {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).xsdPlug).is_null() {
        xmlSchemaSAXUnplug((*reader).xsdPlug);
        (*reader).xsdPlug = NULL as xmlSchemaSAXPlugPtr;
    }
    if !((*reader).xsdValidCtxt).is_null() {
        if (*reader).xsdPreserveCtxt == 0 {
            xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
        }
        (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
    }
    (*reader).xsdPreserveCtxt = 0 as std::ffi::c_int;
    if !((*reader).xsdSchemas).is_null() {
        xmlSchemaFree((*reader).xsdSchemas);
        (*reader).xsdSchemas = NULL as xmlSchemaPtr;
    }
    if xsd.is_null() && ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if !xsd.is_null() {
        let mut pctxt: xmlSchemaParserCtxtPtr = 0 as *mut xmlSchemaParserCtxt;
        pctxt = xmlSchemaNewParserCtxt(xsd);
        if ((*reader).errorFunc).is_some() {
            xmlSchemaSetParserErrors(
                pctxt,
                Some(
                    xmlTextReaderValidityErrorRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                Some(
                    xmlTextReaderValidityWarningRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        (*reader).xsdSchemas = xmlSchemaParse(pctxt);
        xmlSchemaFreeParserCtxt(pctxt);
        if ((*reader).xsdSchemas).is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*reader).xsdValidCtxt = xmlSchemaNewValidCtxt((*reader).xsdSchemas);
        if ((*reader).xsdValidCtxt).is_null() {
            xmlSchemaFree((*reader).xsdSchemas);
            (*reader).xsdSchemas = NULL as xmlSchemaPtr;
            return -(1 as std::ffi::c_int);
        }
        (*reader).xsdPlug = xmlSchemaSAXPlug(
            (*reader).xsdValidCtxt,
            &mut (*(*reader).ctxt).sax,
            &mut (*(*reader).ctxt).userData,
        );
        if ((*reader).xsdPlug).is_null() {
            xmlSchemaFree((*reader).xsdSchemas);
            (*reader).xsdSchemas = NULL as xmlSchemaPtr;
            xmlSchemaFreeValidCtxt((*reader).xsdValidCtxt);
            (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
            return -(1 as std::ffi::c_int);
        }
    } else {
        (*reader).xsdValidCtxt = ctxt;
        (*reader).xsdPreserveCtxt = 1 as std::ffi::c_int;
        (*reader).xsdPlug = xmlSchemaSAXPlug(
            (*reader).xsdValidCtxt,
            &mut (*(*reader).ctxt).sax,
            &mut (*(*reader).ctxt).userData,
        );
        if ((*reader).xsdPlug).is_null() {
            (*reader).xsdValidCtxt = NULL as xmlSchemaValidCtxtPtr;
            (*reader).xsdPreserveCtxt = 0 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
    }
    xmlSchemaValidateSetLocator(
        (*reader).xsdValidCtxt,
        Some(
            xmlTextReaderLocator
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut *const std::ffi::c_char,
                    *mut std::ffi::c_ulong,
                ) -> std::ffi::c_int,
        ),
        reader as *mut std::ffi::c_void,
    );
    if ((*reader).errorFunc).is_some() {
        xmlSchemaSetValidErrors(
            (*reader).xsdValidCtxt,
            Some(
                xmlTextReaderValidityErrorRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            Some(
                xmlTextReaderValidityWarningRelay
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    if ((*reader).sErrorFunc).is_some() {
        xmlSchemaSetValidStructuredErrors(
            (*reader).xsdValidCtxt,
            Some(
                xmlTextReaderValidityStructuredRelay
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
            ),
            reader as *mut std::ffi::c_void,
        );
    }
    (*reader).xsdValidErrors = 0 as std::ffi::c_int;
    (*reader).validate = XML_TEXTREADER_VALIDATE_XSD;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "4576:1"]
pub unsafe extern "C" fn xmlTextReaderSchemaValidateCtxt(
    mut reader: xmlTextReaderPtr,
    mut ctxt: xmlSchemaValidCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlTextReaderSchemaValidateInternal(
        reader,
        NULL as *const std::ffi::c_char,
        ctxt,
        options,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4596:1"]
pub unsafe extern "C" fn xmlTextReaderSchemaValidate(
    mut reader: xmlTextReaderPtr,
    mut xsd: *const std::ffi::c_char,
) -> std::ffi::c_int {
    return xmlTextReaderSchemaValidateInternal(
        reader,
        xsd,
        NULL as xmlSchemaValidCtxtPtr,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4615:1"]
pub unsafe extern "C" fn xmlTextReaderRelaxNGValidateCtxt(
    mut reader: xmlTextReaderPtr,
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlTextReaderRelaxNGValidateInternal(
        reader,
        NULL as *const std::ffi::c_char,
        ctxt,
        options,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4635:1"]
pub unsafe extern "C" fn xmlTextReaderRelaxNGValidate(
    mut reader: xmlTextReaderPtr,
    mut rng: *const std::ffi::c_char,
) -> std::ffi::c_int {
    return xmlTextReaderRelaxNGValidateInternal(
        reader,
        rng,
        NULL as xmlRelaxNGValidCtxtPtr,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4654:1"]
pub unsafe extern "C" fn xmlTextReaderIsNamespaceDecl(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*reader).node).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).curnode).is_null() {
        node = (*reader).curnode;
    } else {
        node = (*reader).node;
    }
    if XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        == (*node).type_0 as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    } else {
        return 0 as std::ffi::c_int;
    };
}
#[no_mangle]
#[c2rust::src_loc = "4681:1"]
pub unsafe extern "C" fn xmlTextReaderConstXmlVersion(
    mut reader: xmlTextReaderPtr,
) -> *const xmlChar {
    let mut doc: xmlDocPtr = NULL as xmlDocPtr;
    if reader.is_null() {
        return 0 as *const xmlChar;
    }
    if !((*reader).doc).is_null() {
        doc = (*reader).doc;
    } else if !((*reader).ctxt).is_null() {
        doc = (*(*reader).ctxt).myDoc;
    }
    if doc.is_null() {
        return 0 as *const xmlChar;
    }
    if ((*doc).version).is_null() {
        return 0 as *const xmlChar;
    } else {
        return xmlDictLookup((*reader).dict, (*doc).version, -(1 as std::ffi::c_int));
    };
}
#[no_mangle]
#[c2rust::src_loc = "4709:1"]
pub unsafe extern "C" fn xmlTextReaderStandalone(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = NULL as xmlDocPtr;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).doc).is_null() {
        doc = (*reader).doc;
    } else if !((*reader).ctxt).is_null() {
        doc = (*(*reader).ctxt).myDoc;
    }
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return (*doc).standalone;
}
#[c2rust::src_loc = "4731:1"]
unsafe extern "C" fn xmlTextReaderBuildMessage(
    mut msg: *const std::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> *mut std::ffi::c_char {
    let mut size: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut chars: std::ffi::c_int = 0;
    let mut larger: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut str: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut aq: ::core::ffi::VaListImpl;
    loop {
        aq = ap.clone();
        chars = vsnprintf(str, size as size_t, msg, aq.as_va_list());
        if chars < 0 as std::ffi::c_int {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"vsnprintf failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            if !str.is_null() {
                xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
            }
            return NULL as *mut std::ffi::c_char;
        }
        if chars < size || size == MAX_ERR_MSG_SIZE {
            break;
        }
        if chars < MAX_ERR_MSG_SIZE {
            size = chars + 1 as std::ffi::c_int;
        } else {
            size = MAX_ERR_MSG_SIZE;
        }
        larger = xmlRealloc.expect("non-null function pointer")(
            str as *mut std::ffi::c_void,
            size as size_t,
        ) as *mut std::ffi::c_char;
        if larger.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlRealloc failed !\n\0" as *const u8 as *const std::ffi::c_char,
            );
            if !str.is_null() {
                xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
            }
            return NULL as *mut std::ffi::c_char;
        }
        str = larger;
    }
    return str;
}
#[no_mangle]
#[c2rust::src_loc = "4775:1"]
pub unsafe extern "C" fn xmlTextReaderLocatorLineNumber(
    mut locator: xmlTextReaderLocatorPtr,
) -> std::ffi::c_int {
    let mut ctx: xmlParserCtxtPtr = locator as xmlParserCtxtPtr;
    let mut ret: std::ffi::c_int = -(1 as std::ffi::c_int);
    if locator.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*ctx).node).is_null() {
        ret = xmlGetLineNo((*ctx).node as *const xmlNode) as std::ffi::c_int;
    } else {
        let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
        input = (*ctx).input;
        if ((*input).filename).is_null() && (*ctx).inputNr > 1 as std::ffi::c_int {
            input = *((*ctx).inputTab).offset(((*ctx).inputNr - 2 as std::ffi::c_int) as isize);
        }
        if !input.is_null() {
            ret = (*input).line;
        } else {
            ret = -(1 as std::ffi::c_int);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4812:1"]
pub unsafe extern "C" fn xmlTextReaderLocatorBaseURI(
    mut locator: xmlTextReaderLocatorPtr,
) -> *mut xmlChar {
    let mut ctx: xmlParserCtxtPtr = locator as xmlParserCtxtPtr;
    let mut ret: *mut xmlChar = NULL as *mut xmlChar;
    if locator.is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*ctx).node).is_null() {
        ret = xmlNodeGetBase(NULL as *const xmlDoc, (*ctx).node as *const xmlNode);
    } else {
        let mut input: xmlParserInputPtr = 0 as *mut xmlParserInput;
        input = (*ctx).input;
        if ((*input).filename).is_null() && (*ctx).inputNr > 1 as std::ffi::c_int {
            input = *((*ctx).inputTab).offset(((*ctx).inputNr - 2 as std::ffi::c_int) as isize);
        }
        if !input.is_null() {
            ret = xmlStrdup((*input).filename as *mut xmlChar);
        } else {
            ret = NULL as *mut xmlChar;
        }
    }
    return ret;
}
#[c2rust::src_loc = "4840:1"]
unsafe extern "C" fn xmlTextReaderGenericError(
    mut ctxt: *mut std::ffi::c_void,
    mut severity: xmlParserSeverities,
    mut str: *mut std::ffi::c_char,
) {
    let mut ctx: xmlParserCtxtPtr = ctxt as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctx)._private as xmlTextReaderPtr;
    if !str.is_null() {
        if ((*reader).errorFunc).is_some() {
            ((*reader).errorFunc).expect("non-null function pointer")(
                (*reader).errorFuncArg,
                str,
                severity,
                ctx as xmlTextReaderLocatorPtr,
            );
        }
        xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "4856:1"]
unsafe extern "C" fn xmlTextReaderStructuredError(
    mut ctxt: *mut std::ffi::c_void,
    mut error: xmlErrorPtr,
) {
    let mut ctx: xmlParserCtxtPtr = ctxt as xmlParserCtxtPtr;
    let mut reader: xmlTextReaderPtr = (*ctx)._private as xmlTextReaderPtr;
    if !error.is_null() && ((*reader).sErrorFunc).is_some() {
        ((*reader).sErrorFunc).expect("non-null function pointer")((*reader).errorFuncArg, error);
    }
}
#[c2rust::src_loc = "4868:1"]
unsafe extern "C" fn xmlTextReaderError(
    mut ctxt: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    xmlTextReaderGenericError(
        ctxt,
        XML_PARSER_SEVERITY_ERROR,
        xmlTextReaderBuildMessage(msg, ap.as_va_list()),
    );
}
#[c2rust::src_loc = "4881:1"]
unsafe extern "C" fn xmlTextReaderWarning(
    mut ctxt: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    xmlTextReaderGenericError(
        ctxt,
        XML_PARSER_SEVERITY_WARNING,
        xmlTextReaderBuildMessage(msg, ap.as_va_list()),
    );
}
#[c2rust::src_loc = "4893:1"]
unsafe extern "C" fn xmlTextReaderValidityError(
    mut ctxt: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaListImpl;
    let mut len: std::ffi::c_int = xmlStrlen(msg as *const xmlChar);
    if len > 1 as std::ffi::c_int
        && *msg.offset((len - 2 as std::ffi::c_int) as isize) as std::ffi::c_int != ':' as i32
    {
        ap = args.clone();
        xmlTextReaderGenericError(
            ctxt,
            XML_PARSER_SEVERITY_VALIDITY_ERROR,
            xmlTextReaderBuildMessage(msg, ap.as_va_list()),
        );
    }
}
#[c2rust::src_loc = "4913:1"]
unsafe extern "C" fn xmlTextReaderValidityWarning(
    mut ctxt: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaListImpl;
    let mut len: std::ffi::c_int = xmlStrlen(msg as *const xmlChar);
    if len != 0 as std::ffi::c_int
        && *msg.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int != ':' as i32
    {
        ap = args.clone();
        xmlTextReaderGenericError(
            ctxt,
            XML_PARSER_SEVERITY_VALIDITY_WARNING,
            xmlTextReaderBuildMessage(msg, ap.as_va_list()),
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "4943:1"]
pub unsafe extern "C" fn xmlTextReaderSetErrorHandler(
    mut reader: xmlTextReaderPtr,
    mut f: xmlTextReaderErrorFunc,
    mut arg: *mut std::ffi::c_void,
) {
    if f.is_some() {
        (*(*(*reader).ctxt).sax).error = Some(
            xmlTextReaderError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as errorSAXFunc;
        (*(*(*reader).ctxt).sax).serror = ::core::mem::transmute::<
            libc::intptr_t,
            xmlStructuredErrorFunc,
        >(NULL as libc::intptr_t);
        (*(*reader).ctxt).vctxt.error = Some(
            xmlTextReaderValidityError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityErrorFunc;
        (*(*(*reader).ctxt).sax).warning = Some(
            xmlTextReaderWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
        (*(*reader).ctxt).vctxt.warning = Some(
            xmlTextReaderValidityWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityWarningFunc;
        (*reader).errorFunc = f;
        (*reader).sErrorFunc = ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).errorFuncArg = arg;
        if !((*reader).rngValidCtxt).is_null() {
            xmlRelaxNGSetValidErrors(
                (*reader).rngValidCtxt,
                Some(
                    xmlTextReaderValidityErrorRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                Some(
                    xmlTextReaderValidityWarningRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlRelaxNGSetValidStructuredErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        if !((*reader).xsdValidCtxt).is_null() {
            xmlSchemaSetValidErrors(
                (*reader).xsdValidCtxt,
                Some(
                    xmlTextReaderValidityErrorRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                Some(
                    xmlTextReaderValidityWarningRelay
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlSchemaSetValidStructuredErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
    } else {
        (*(*(*reader).ctxt).sax).error = Some(
            xmlParserError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as errorSAXFunc;
        (*(*reader).ctxt).vctxt.error = Some(
            xmlParserValidityError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityErrorFunc;
        (*(*(*reader).ctxt).sax).warning = Some(
            xmlParserWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
        (*(*reader).ctxt).vctxt.warning = Some(
            xmlParserValidityWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityWarningFunc;
        (*reader).errorFunc = ::core::mem::transmute::<libc::intptr_t, xmlTextReaderErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).sErrorFunc = ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).errorFuncArg = NULL as *mut std::ffi::c_void;
        if !((*reader).rngValidCtxt).is_null() {
            xmlRelaxNGSetValidErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlRelaxNGSetValidStructuredErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        if !((*reader).xsdValidCtxt).is_null() {
            xmlSchemaSetValidErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlSchemaSetValidStructuredErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "5010:1"]
pub unsafe extern "C" fn xmlTextReaderSetStructuredErrorHandler(
    mut reader: xmlTextReaderPtr,
    mut f: xmlStructuredErrorFunc,
    mut arg: *mut std::ffi::c_void,
) {
    if f.is_some() {
        (*(*(*reader).ctxt).sax).error =
            ::core::mem::transmute::<libc::intptr_t, errorSAXFunc>(NULL as libc::intptr_t);
        (*(*(*reader).ctxt).sax).serror = Some(
            xmlTextReaderStructuredError
                as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
        ) as xmlStructuredErrorFunc;
        (*(*reader).ctxt).vctxt.error = Some(
            xmlTextReaderValidityError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityErrorFunc;
        (*(*(*reader).ctxt).sax).warning = Some(
            xmlTextReaderWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
        (*(*reader).ctxt).vctxt.warning = Some(
            xmlTextReaderValidityWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityWarningFunc;
        (*reader).sErrorFunc = f;
        (*reader).errorFunc = ::core::mem::transmute::<libc::intptr_t, xmlTextReaderErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).errorFuncArg = arg;
        if !((*reader).rngValidCtxt).is_null() {
            xmlRelaxNGSetValidErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlRelaxNGSetValidStructuredErrors(
                (*reader).rngValidCtxt,
                Some(
                    xmlTextReaderValidityStructuredRelay
                        as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        if !((*reader).xsdValidCtxt).is_null() {
            xmlSchemaSetValidErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlSchemaSetValidStructuredErrors(
                (*reader).xsdValidCtxt,
                Some(
                    xmlTextReaderValidityStructuredRelay
                        as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
                ),
                reader as *mut std::ffi::c_void,
            );
        }
    } else {
        (*(*(*reader).ctxt).sax).error = Some(
            xmlParserError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as errorSAXFunc;
        (*(*(*reader).ctxt).sax).serror = ::core::mem::transmute::<
            libc::intptr_t,
            xmlStructuredErrorFunc,
        >(NULL as libc::intptr_t);
        (*(*reader).ctxt).vctxt.error = Some(
            xmlParserValidityError
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityErrorFunc;
        (*(*(*reader).ctxt).sax).warning = Some(
            xmlParserWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
        (*(*reader).ctxt).vctxt.warning = Some(
            xmlParserValidityWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as xmlValidityWarningFunc;
        (*reader).errorFunc = ::core::mem::transmute::<libc::intptr_t, xmlTextReaderErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).sErrorFunc = ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*reader).errorFuncArg = NULL as *mut std::ffi::c_void;
        if !((*reader).rngValidCtxt).is_null() {
            xmlRelaxNGSetValidErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlRelaxNGSetValidStructuredErrors(
                (*reader).rngValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
        if !((*reader).xsdValidCtxt).is_null() {
            xmlSchemaSetValidErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                ::core::mem::transmute::<libc::intptr_t, xmlSchemaValidityWarningFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
            xmlSchemaSetValidStructuredErrors(
                (*reader).xsdValidCtxt,
                ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                    NULL as libc::intptr_t,
                ),
                reader as *mut std::ffi::c_void,
            );
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "5074:1"]
pub unsafe extern "C" fn xmlTextReaderIsValid(mut reader: xmlTextReaderPtr) -> std::ffi::c_int {
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_RNG as std::ffi::c_int as std::ffi::c_uint
    {
        return ((*reader).rngValidErrors == 0 as std::ffi::c_int) as std::ffi::c_int;
    }
    if (*reader).validate as std::ffi::c_uint
        == XML_TEXTREADER_VALIDATE_XSD as std::ffi::c_int as std::ffi::c_uint
    {
        return ((*reader).xsdValidErrors == 0 as std::ffi::c_int) as std::ffi::c_int;
    }
    if !((*reader).ctxt).is_null() && (*(*reader).ctxt).validate == 1 as std::ffi::c_int {
        return (*(*reader).ctxt).valid;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5098:1"]
pub unsafe extern "C" fn xmlTextReaderGetErrorHandler(
    mut reader: xmlTextReaderPtr,
    mut f: *mut xmlTextReaderErrorFunc,
    mut arg: *mut *mut std::ffi::c_void,
) {
    if !f.is_null() {
        *f = (*reader).errorFunc;
    }
    if !arg.is_null() {
        *arg = (*reader).errorFuncArg;
    }
}
#[no_mangle]
#[c2rust::src_loc = "5126:1"]
pub unsafe extern "C" fn xmlTextReaderSetup(
    mut reader: xmlTextReaderPtr,
    mut input: xmlParserInputBufferPtr,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if reader.is_null() {
        if !input.is_null() {
            xmlFreeParserInputBuffer(input);
        }
        return -(1 as std::ffi::c_int);
    }
    options |= XML_PARSE_COMPACT as std::ffi::c_int;
    (*reader).doc = NULL as xmlDocPtr;
    (*reader).entNr = 0 as std::ffi::c_int;
    (*reader).parserFlags = options;
    (*reader).validate = XML_TEXTREADER_NOT_VALIDATE;
    if !input.is_null()
        && !((*reader).input).is_null()
        && (*reader).allocs & XML_TEXTREADER_INPUT != 0
    {
        xmlFreeParserInputBuffer((*reader).input);
        (*reader).input = NULL as xmlParserInputBufferPtr;
        (*reader).allocs -= XML_TEXTREADER_INPUT;
    }
    if !input.is_null() {
        (*reader).input = input;
        (*reader).allocs |= XML_TEXTREADER_INPUT;
    }
    if ((*reader).buffer).is_null() {
        (*reader).buffer = xmlBufCreateSize(100 as size_t);
    }
    if ((*reader).buffer).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlTextReaderSetup : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlBufSetAllocationScheme((*reader).buffer, XML_BUFFER_ALLOC_BOUNDED);
    if ((*reader).sax).is_null() {
        (*reader).sax = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            xmlSAXHandler,
        >() as size_t) as *mut xmlSAXHandler as xmlSAXHandlerPtr;
    }
    if ((*reader).sax).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlTextReaderSetup : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlSAXVersion((*reader).sax as *mut xmlSAXHandler, 2 as std::ffi::c_int);
    (*reader).startElement = (*(*reader).sax).startElement;
    (*(*reader).sax).startElement = Some(
        xmlTextReaderStartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*reader).endElement = (*(*reader).sax).endElement;
    (*(*reader).sax).endElement = Some(
        xmlTextReaderEndElement
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    if (*(*reader).sax).initialized == XML_SAX2_MAGIC {
        (*reader).startElementNs = (*(*reader).sax).startElementNs;
        (*(*reader).sax).startElementNs = Some(
            xmlTextReaderStartElementNs
                as unsafe extern "C" fn(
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
        ) as startElementNsSAX2Func;
        (*reader).endElementNs = (*(*reader).sax).endElementNs;
        (*(*reader).sax).endElementNs = Some(
            xmlTextReaderEndElementNs
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ) as endElementNsSAX2Func;
    } else {
        (*reader).startElementNs = ::core::mem::transmute::<libc::intptr_t, startElementNsSAX2Func>(
            NULL as libc::intptr_t,
        );
        (*reader).endElementNs =
            ::core::mem::transmute::<libc::intptr_t, endElementNsSAX2Func>(NULL as libc::intptr_t);
    }
    (*reader).characters = (*(*reader).sax).characters;
    (*(*reader).sax).characters = Some(
        xmlTextReaderCharacters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*(*reader).sax).ignorableWhitespace = Some(
        xmlTextReaderCharacters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*reader).cdataBlock = (*(*reader).sax).cdataBlock;
    (*(*reader).sax).cdataBlock = Some(
        xmlTextReaderCDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*reader).mode = XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int;
    (*reader).node = NULL as xmlNodePtr;
    (*reader).curnode = NULL as xmlNodePtr;
    if !input.is_null() {
        if xmlBufUse((*(*reader).input).buffer) < 4 as size_t {
            xmlParserInputBufferRead(input, 4 as std::ffi::c_int);
        }
        if ((*reader).ctxt).is_null() {
            if xmlBufUse((*(*reader).input).buffer) >= 4 as size_t {
                (*reader).ctxt = xmlCreatePushParserCtxt(
                    (*reader).sax,
                    NULL as *mut std::ffi::c_void,
                    xmlBufContent((*(*reader).input).buffer as *const xmlBuf)
                        as *const std::ffi::c_char,
                    4 as std::ffi::c_int,
                    URL,
                );
                (*reader).base = 0 as std::ffi::c_uint;
                (*reader).cur = 4 as std::ffi::c_uint;
            } else {
                (*reader).ctxt = xmlCreatePushParserCtxt(
                    (*reader).sax,
                    NULL as *mut std::ffi::c_void,
                    NULL as *const std::ffi::c_char,
                    0 as std::ffi::c_int,
                    URL,
                );
                (*reader).base = 0 as std::ffi::c_uint;
                (*reader).cur = 0 as std::ffi::c_uint;
            }
        } else {
            let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
            let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
            let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
            xmlCtxtReset((*reader).ctxt);
            buf = xmlAllocParserInputBuffer(enc);
            if buf.is_null() {
                return -(1 as std::ffi::c_int);
            }
            inputStream = xmlNewInputStream((*reader).ctxt);
            if inputStream.is_null() {
                xmlFreeParserInputBuffer(buf);
                return -(1 as std::ffi::c_int);
            }
            if URL.is_null() {
                (*inputStream).filename = NULL as *const std::ffi::c_char;
            } else {
                (*inputStream).filename =
                    xmlCanonicPath(URL as *const xmlChar) as *mut std::ffi::c_char;
            }
            (*inputStream).buf = buf;
            xmlBufResetInput((*buf).buffer, inputStream);
            inputPush((*reader).ctxt, inputStream);
            (*reader).cur = 0 as std::ffi::c_uint;
        }
        if ((*reader).ctxt).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlTextReaderSetup : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if !((*reader).dict).is_null() {
        if !((*(*reader).ctxt).dict).is_null() {
            if (*reader).dict != (*(*reader).ctxt).dict {
                xmlDictFree((*reader).dict);
                (*reader).dict = (*(*reader).ctxt).dict;
            }
        } else {
            (*(*reader).ctxt).dict = (*reader).dict;
        }
    } else {
        if ((*(*reader).ctxt).dict).is_null() {
            (*(*reader).ctxt).dict = xmlDictCreate();
        }
        (*reader).dict = (*(*reader).ctxt).dict;
    }
    (*(*reader).ctxt)._private = reader as *mut std::ffi::c_void;
    (*(*reader).ctxt).linenumbers = 1 as std::ffi::c_int;
    (*(*reader).ctxt).dictNames = 1 as std::ffi::c_int;
    (*(*reader).ctxt).docdict = 1 as std::ffi::c_int;
    (*(*reader).ctxt).parseMode = XML_PARSE_READER;
    if !((*reader).xincctxt).is_null() {
        xmlXIncludeFreeContext((*reader).xincctxt);
        (*reader).xincctxt = NULL as xmlXIncludeCtxtPtr;
    }
    if options & XML_PARSE_XINCLUDE as std::ffi::c_int != 0 {
        (*reader).xinclude = 1 as std::ffi::c_int;
        (*reader).xinclude_name = xmlDictLookup(
            (*reader).dict,
            XINCLUDE_NODE.as_ptr() as *const xmlChar,
            -(1 as std::ffi::c_int),
        );
        options -= XML_PARSE_XINCLUDE as std::ffi::c_int;
    } else {
        (*reader).xinclude = 0 as std::ffi::c_int;
    }
    (*reader).in_xinclude = 0 as std::ffi::c_int;
    if ((*reader).patternTab).is_null() {
        (*reader).patternNr = 0 as std::ffi::c_int;
        (*reader).patternMax = 0 as std::ffi::c_int;
    }
    while (*reader).patternNr > 0 as std::ffi::c_int {
        (*reader).patternNr -= 1;
        if !(*((*reader).patternTab).offset((*reader).patternNr as isize)).is_null() {
            xmlFreePattern(*((*reader).patternTab).offset((*reader).patternNr as isize));
            let ref mut fresh5 = *((*reader).patternTab).offset((*reader).patternNr as isize);
            *fresh5 = NULL as xmlPatternPtr;
        }
    }
    if options & XML_PARSE_DTDVALID as std::ffi::c_int != 0 {
        (*reader).validate = XML_TEXTREADER_VALIDATE_DTD;
    }
    xmlCtxtUseOptions((*reader).ctxt, options);
    if !encoding.is_null() {
        let mut hdlr: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
        hdlr = xmlFindCharEncodingHandler(encoding);
        if !hdlr.is_null() {
            xmlSwitchToEncoding((*reader).ctxt, hdlr);
        }
    }
    if !URL.is_null()
        && !((*(*reader).ctxt).input).is_null()
        && ((*(*(*reader).ctxt).input).filename).is_null()
    {
        (*(*(*reader).ctxt).input).filename =
            xmlStrdup(URL as *const xmlChar) as *mut std::ffi::c_char;
    }
    (*reader).doc = NULL as xmlDocPtr;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5333:1"]
pub unsafe extern "C" fn xmlTextReaderByteConsumed(
    mut reader: xmlTextReaderPtr,
) -> std::ffi::c_long {
    if reader.is_null() || ((*reader).ctxt).is_null() {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    return xmlByteConsumed((*reader).ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "5349:1"]
pub unsafe extern "C" fn xmlReaderWalker(mut doc: xmlDocPtr) -> xmlTextReaderPtr {
    let mut ret: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    if doc.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlTextReader>() as size_t
    ) as xmlTextReaderPtr;
    if ret.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlNewTextReader : malloc failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlTextReaderPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlTextReader>() as size_t,
    );
    (*ret).entNr = 0 as std::ffi::c_int;
    (*ret).input = NULL as xmlParserInputBufferPtr;
    (*ret).mode = XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int;
    (*ret).node = NULL as xmlNodePtr;
    (*ret).curnode = NULL as xmlNodePtr;
    (*ret).base = 0 as std::ffi::c_uint;
    (*ret).cur = 0 as std::ffi::c_uint;
    (*ret).allocs = XML_TEXTREADER_CTXT;
    (*ret).doc = doc;
    (*ret).state = XML_TEXTREADER_START;
    (*ret).dict = xmlDictCreate();
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5390:1"]
pub unsafe extern "C" fn xmlReaderForDoc(
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlTextReaderPtr {
    let mut len: std::ffi::c_int = 0;
    if cur.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    len = xmlStrlen(cur);
    return xmlReaderForMemory(cur as *const std::ffi::c_char, len, URL, encoding, options);
}
#[no_mangle]
#[c2rust::src_loc = "5415:1"]
pub unsafe extern "C" fn xmlReaderForFile(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlTextReaderPtr {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    reader = xmlNewTextReaderFilename(filename);
    if reader.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    xmlTextReaderSetup(
        reader,
        NULL as xmlParserInputBufferPtr,
        NULL as *const std::ffi::c_char,
        encoding,
        options,
    );
    return reader;
}
#[no_mangle]
#[c2rust::src_loc = "5440:1"]
pub unsafe extern "C" fn xmlReaderForMemory(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlTextReaderPtr {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    buf = xmlParserInputBufferCreateStatic(buffer, size, XML_CHAR_ENCODING_NONE);
    if buf.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    reader = xmlNewTextReader(buf, URL);
    if reader.is_null() {
        xmlFreeParserInputBuffer(buf);
        return 0 as xmlTextReaderPtr;
    }
    (*reader).allocs |= XML_TEXTREADER_INPUT;
    xmlTextReaderSetup(
        reader,
        NULL as xmlParserInputBufferPtr,
        URL,
        encoding,
        options,
    );
    return reader;
}
#[no_mangle]
#[c2rust::src_loc = "5476:1"]
pub unsafe extern "C" fn xmlReaderForFd(
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlTextReaderPtr {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if fd < 0 as std::ffi::c_int {
        return 0 as xmlTextReaderPtr;
    }
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return 0 as xmlTextReaderPtr;
    }
    (*input).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
    reader = xmlNewTextReader(input, URL);
    if reader.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlTextReaderPtr;
    }
    (*reader).allocs |= XML_TEXTREADER_INPUT;
    xmlTextReaderSetup(
        reader,
        NULL as xmlParserInputBufferPtr,
        URL,
        encoding,
        options,
    );
    return reader;
}
#[no_mangle]
#[c2rust::src_loc = "5513:1"]
pub unsafe extern "C" fn xmlReaderForIO(
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlTextReaderPtr {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if ioread.is_none() {
        return 0 as xmlTextReaderPtr;
    }
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return 0 as xmlTextReaderPtr;
    }
    reader = xmlNewTextReader(input, URL);
    if reader.is_null() {
        xmlFreeParserInputBuffer(input);
        return 0 as xmlTextReaderPtr;
    }
    (*reader).allocs |= XML_TEXTREADER_INPUT;
    xmlTextReaderSetup(
        reader,
        NULL as xmlParserInputBufferPtr,
        URL,
        encoding,
        options,
    );
    return reader;
}
#[no_mangle]
#[c2rust::src_loc = "5551:1"]
pub unsafe extern "C" fn xmlReaderNewWalker(
    mut reader: xmlTextReaderPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*reader).input).is_null() {
        xmlFreeParserInputBuffer((*reader).input);
    }
    if !((*reader).ctxt).is_null() {
        xmlCtxtReset((*reader).ctxt);
    }
    (*reader).entNr = 0 as std::ffi::c_int;
    (*reader).input = NULL as xmlParserInputBufferPtr;
    (*reader).mode = XML_TEXTREADER_MODE_INITIAL as std::ffi::c_int;
    (*reader).node = NULL as xmlNodePtr;
    (*reader).curnode = NULL as xmlNodePtr;
    (*reader).base = 0 as std::ffi::c_uint;
    (*reader).cur = 0 as std::ffi::c_uint;
    (*reader).allocs = XML_TEXTREADER_CTXT;
    (*reader).doc = doc;
    (*reader).state = XML_TEXTREADER_START;
    if ((*reader).dict).is_null() {
        if !((*reader).ctxt).is_null() && !((*(*reader).ctxt).dict).is_null() {
            (*reader).dict = (*(*reader).ctxt).dict;
        } else {
            (*reader).dict = xmlDictCreate();
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5599:1"]
pub unsafe extern "C" fn xmlReaderNewDoc(
    mut reader: xmlTextReaderPtr,
    mut cur: *const xmlChar,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut len: std::ffi::c_int = 0;
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    len = xmlStrlen(cur);
    return xmlReaderNewMemory(
        reader,
        cur as *const std::ffi::c_char,
        len,
        URL,
        encoding,
        options,
    );
}
#[no_mangle]
#[c2rust::src_loc = "5629:1"]
pub unsafe extern "C" fn xmlReaderNewFile(
    mut reader: xmlTextReaderPtr,
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if filename.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    input = xmlParserInputBufferCreateFilename(filename, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlTextReaderSetup(reader, input, filename, encoding, options);
}
#[no_mangle]
#[c2rust::src_loc = "5663:1"]
pub unsafe extern "C" fn xmlReaderNewMemory(
    mut reader: xmlTextReaderPtr,
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    input = xmlParserInputBufferCreateStatic(buffer, size, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlTextReaderSetup(reader, input, URL, encoding, options);
}
#[no_mangle]
#[c2rust::src_loc = "5698:1"]
pub unsafe extern "C" fn xmlReaderNewFd(
    mut reader: xmlTextReaderPtr,
    mut fd: std::ffi::c_int,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if fd < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    input = xmlParserInputBufferCreateFd(fd, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*input).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
    return xmlTextReaderSetup(reader, input, URL, encoding, options);
}
#[no_mangle]
#[c2rust::src_loc = "5733:1"]
pub unsafe extern "C" fn xmlReaderNewIO(
    mut reader: xmlTextReaderPtr,
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut input: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if ioread.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    input = xmlParserInputBufferCreateIO(ioread, ioclose, ioctx, XML_CHAR_ENCODING_NONE);
    if input.is_null() {
        if ioclose.is_some() {
            ioclose.expect("non-null function pointer")(ioctx);
        }
        return -(1 as std::ffi::c_int);
    }
    return xmlTextReaderSetup(reader, input, URL, encoding, options);
}
