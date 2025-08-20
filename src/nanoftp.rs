use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:18"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:18"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:18"]
pub mod types_h {
    #[c2rust::src_loc = "38:1"]
    pub type __uint8_t = u8;
    #[c2rust::src_loc = "40:1"]
    pub type __uint16_t = u16;
    #[c2rust::src_loc = "42:1"]
    pub type __uint32_t = u32;
    #[c2rust::src_loc = "160:1"]
    pub type __time_t = std::ffi::c_long;
    #[c2rust::src_loc = "162:1"]
    pub type __suseconds_t = std::ffi::c_long;
    #[c2rust::src_loc = "194:1"]
    pub type __ssize_t = std::ffi::c_long;
    #[c2rust::src_loc = "210:1"]
    pub type __socklen_t = std::ffi::c_uint;
}
#[c2rust::header_src = "/usr/include/stdio.h:18"]
pub mod stdio_h {
    #[c2rust::src_loc = "78:1"]
    pub type ssize_t = __ssize_t;
    use super::__stddef_size_t_h::size_t;
    use super::types_h::__ssize_t;
    extern "C" {
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "468:1"]
        pub fn sscanf(
            __s: *const std::ffi::c_char,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/types/struct_timeval.h:24"]
pub mod struct_timeval_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "8:8"]
    pub struct timeval {
        pub tv_sec: __time_t,
        pub tv_usec: __suseconds_t,
    }
    use super::types_h::{__suseconds_t, __time_t};
}
#[c2rust::header_src = "/usr/include/sys/select.h:24"]
pub mod select_h {
    #[c2rust::src_loc = "49:1"]
    pub type __fd_mask = std::ffi::c_long;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "59:9"]
    pub struct fd_set {
        pub __fds_bits: [__fd_mask; 16],
    }
    use super::struct_timeval_h::timeval;
    extern "C" {
        #[c2rust::src_loc = "102:1"]
        pub fn select(
            __nfds: std::ffi::c_int,
            __readfds: *mut fd_set,
            __writefds: *mut fd_set,
            __exceptfds: *mut fd_set,
            __timeout: *mut timeval,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/unistd.h:27"]
pub mod unistd_h {
    #[c2rust::src_loc = "274:1"]
    pub type socklen_t = __socklen_t;
    use super::types_h::__socklen_t;
    extern "C" {
        #[c2rust::src_loc = "358:1"]
        pub fn close(__fd: std::ffi::c_int) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/socket_type.h:30"]
pub mod socket_type_h {
    #[c2rust::src_loc = "24:1"]
    pub type __socket_type = std::ffi::c_uint;
    #[c2rust::src_loc = "52:3"]
    pub const SOCK_NONBLOCK: __socket_type = 2048;
    #[c2rust::src_loc = "49:3"]
    pub const SOCK_CLOEXEC: __socket_type = 524288;
    #[c2rust::src_loc = "41:3"]
    pub const SOCK_PACKET: __socket_type = 10;
    #[c2rust::src_loc = "39:3"]
    pub const SOCK_DCCP: __socket_type = 6;
    #[c2rust::src_loc = "36:3"]
    pub const SOCK_SEQPACKET: __socket_type = 5;
    #[c2rust::src_loc = "34:3"]
    pub const SOCK_RDM: __socket_type = 4;
    #[c2rust::src_loc = "32:3"]
    pub const SOCK_RAW: __socket_type = 3;
    #[c2rust::src_loc = "29:3"]
    pub const SOCK_DGRAM: __socket_type = 2;
    #[c2rust::src_loc = "26:3"]
    pub const SOCK_STREAM: __socket_type = 1;
}
#[c2rust::header_src = "/usr/include/bits/sockaddr.h:30"]
pub mod sockaddr_h {
    #[c2rust::src_loc = "28:1"]
    pub type sa_family_t = std::ffi::c_ushort;
}
#[c2rust::header_src = "/usr/include/bits/socket.h:30"]
pub mod socket_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "184:39"]
    pub struct sockaddr {
        pub sa_family: sa_family_t,
        pub sa_data: [std::ffi::c_char; 14],
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "197:39"]
    pub struct sockaddr_storage {
        pub ss_family: sa_family_t,
        pub __ss_padding: [std::ffi::c_char; 118],
        pub __ss_align: std::ffi::c_ulong,
    }
    use super::sockaddr_h::sa_family_t;
}
#[c2rust::header_src = "/usr/include/bits/stdint-uintn.h:33"]
pub mod stdint_uintn_h {
    #[c2rust::src_loc = "24:1"]
    pub type uint8_t = __uint8_t;
    #[c2rust::src_loc = "25:1"]
    pub type uint16_t = __uint16_t;
    #[c2rust::src_loc = "26:1"]
    pub type uint32_t = __uint32_t;
    use super::types_h::{__uint16_t, __uint32_t, __uint8_t};
}
#[c2rust::header_src = "/usr/include/netinet/in.h:33"]
pub mod in_h {
    #[c2rust::src_loc = "30:1"]
    pub type in_addr_t = uint32_t;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "31:8"]
    pub struct in_addr {
        pub s_addr: in_addr_t,
    }
    #[c2rust::src_loc = "40:1"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "100:5"]
    pub const IPPROTO_MAX: C2RustUnnamed = 263;
    #[c2rust::src_loc = "98:5"]
    pub const IPPROTO_MPTCP: C2RustUnnamed = 262;
    #[c2rust::src_loc = "96:5"]
    pub const IPPROTO_SMC: C2RustUnnamed = 256;
    #[c2rust::src_loc = "94:5"]
    pub const IPPROTO_RAW: C2RustUnnamed = 255;
    #[c2rust::src_loc = "92:5"]
    pub const IPPROTO_ETHERNET: C2RustUnnamed = 143;
    #[c2rust::src_loc = "90:5"]
    pub const IPPROTO_MPLS: C2RustUnnamed = 137;
    #[c2rust::src_loc = "88:5"]
    pub const IPPROTO_UDPLITE: C2RustUnnamed = 136;
    #[c2rust::src_loc = "86:5"]
    pub const IPPROTO_SCTP: C2RustUnnamed = 132;
    #[c2rust::src_loc = "84:5"]
    pub const IPPROTO_L2TP: C2RustUnnamed = 115;
    #[c2rust::src_loc = "82:5"]
    pub const IPPROTO_COMP: C2RustUnnamed = 108;
    #[c2rust::src_loc = "80:5"]
    pub const IPPROTO_PIM: C2RustUnnamed = 103;
    #[c2rust::src_loc = "78:5"]
    pub const IPPROTO_ENCAP: C2RustUnnamed = 98;
    #[c2rust::src_loc = "76:5"]
    pub const IPPROTO_BEETPH: C2RustUnnamed = 94;
    #[c2rust::src_loc = "74:5"]
    pub const IPPROTO_MTP: C2RustUnnamed = 92;
    #[c2rust::src_loc = "72:5"]
    pub const IPPROTO_AH: C2RustUnnamed = 51;
    #[c2rust::src_loc = "70:5"]
    pub const IPPROTO_ESP: C2RustUnnamed = 50;
    #[c2rust::src_loc = "68:5"]
    pub const IPPROTO_GRE: C2RustUnnamed = 47;
    #[c2rust::src_loc = "66:5"]
    pub const IPPROTO_RSVP: C2RustUnnamed = 46;
    #[c2rust::src_loc = "64:5"]
    pub const IPPROTO_IPV6: C2RustUnnamed = 41;
    #[c2rust::src_loc = "62:5"]
    pub const IPPROTO_DCCP: C2RustUnnamed = 33;
    #[c2rust::src_loc = "60:5"]
    pub const IPPROTO_TP: C2RustUnnamed = 29;
    #[c2rust::src_loc = "58:5"]
    pub const IPPROTO_IDP: C2RustUnnamed = 22;
    #[c2rust::src_loc = "56:5"]
    pub const IPPROTO_UDP: C2RustUnnamed = 17;
    #[c2rust::src_loc = "54:5"]
    pub const IPPROTO_PUP: C2RustUnnamed = 12;
    #[c2rust::src_loc = "52:5"]
    pub const IPPROTO_EGP: C2RustUnnamed = 8;
    #[c2rust::src_loc = "50:5"]
    pub const IPPROTO_TCP: C2RustUnnamed = 6;
    #[c2rust::src_loc = "48:5"]
    pub const IPPROTO_IPIP: C2RustUnnamed = 4;
    #[c2rust::src_loc = "46:5"]
    pub const IPPROTO_IGMP: C2RustUnnamed = 2;
    #[c2rust::src_loc = "44:5"]
    pub const IPPROTO_ICMP: C2RustUnnamed = 1;
    #[c2rust::src_loc = "42:5"]
    pub const IPPROTO_IP: C2RustUnnamed = 0;
    #[c2rust::src_loc = "127:1"]
    pub type in_port_t = uint16_t;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "223:8"]
    pub struct in6_addr {
        pub __in6_u: C2RustUnnamed_0,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "225:5"]
    pub union C2RustUnnamed_0 {
        pub __u6_addr8: [uint8_t; 16],
        pub __u6_addr16: [uint16_t; 8],
        pub __u6_addr32: [uint32_t; 4],
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "249:39"]
    pub struct sockaddr_in {
        pub sin_family: sa_family_t,
        pub sin_port: in_port_t,
        pub sin_addr: in_addr,
        pub sin_zero: [std::ffi::c_uchar; 8],
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "266:39"]
    pub struct sockaddr_in6 {
        pub sin6_family: sa_family_t,
        pub sin6_port: in_port_t,
        pub sin6_flowinfo: uint32_t,
        pub sin6_addr: in6_addr,
        pub sin6_scope_id: uint32_t,
    }
    use super::sockaddr_h::sa_family_t;
    use super::stdint_uintn_h::{uint16_t, uint32_t, uint8_t};
}
#[c2rust::header_src = "/usr/include/netdb.h:39"]
pub mod netdb_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "98:8"]
    pub struct hostent {
        pub h_name: *mut std::ffi::c_char,
        pub h_aliases: *mut *mut std::ffi::c_char,
        pub h_addrtype: std::ffi::c_int,
        pub h_length: std::ffi::c_int,
        pub h_addr_list: *mut *mut std::ffi::c_char,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "565:8"]
    pub struct addrinfo {
        pub ai_flags: std::ffi::c_int,
        pub ai_family: std::ffi::c_int,
        pub ai_socktype: std::ffi::c_int,
        pub ai_protocol: std::ffi::c_int,
        pub ai_addrlen: socklen_t,
        pub ai_addr: *mut sockaddr,
        pub ai_canonname: *mut std::ffi::c_char,
        pub ai_next: *mut addrinfo,
    }
    use super::socket_h::sockaddr;
    use super::unistd_h::socklen_t;
    extern "C" {
        #[c2rust::src_loc = "142:1"]
        pub fn gethostbyname(__name: *const std::ffi::c_char) -> *mut hostent;
        #[c2rust::src_loc = "660:1"]
        pub fn getaddrinfo(
            __name: *const std::ffi::c_char,
            __service: *const std::ffi::c_char,
            __req: *const addrinfo,
            __pai: *mut *mut addrinfo,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "666:1"]
        pub fn freeaddrinfo(__ai: *mut addrinfo);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:63"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "87:1"]
    pub type xmlStrdupFunc =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:63"]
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
    use super::dict_h::_xmlDict;
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:63"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:63"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "36:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed_1 = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed_1 = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed_1 = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed_1 = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed_1 = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed_1 = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed_1 = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed_1 = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed_1 = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed_1 = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed_1 = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed_1 = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed_1 = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed_1 = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed_1 = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed_1 = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed_1 = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed_1 = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed_1 = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed_1 = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed_1 = 9;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed_1 = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed_1 = 6;
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed_1 = 5;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed_1 = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed_1 = 0;
    #[c2rust::src_loc = "99:9"]
    pub type C2RustUnnamed_2 = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: C2RustUnnamed_2 = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: C2RustUnnamed_2 = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: C2RustUnnamed_2 = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: C2RustUnnamed_2 = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: C2RustUnnamed_2 = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: C2RustUnnamed_2 = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: C2RustUnnamed_2 = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: C2RustUnnamed_2 = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: C2RustUnnamed_2 = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: C2RustUnnamed_2 = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: C2RustUnnamed_2 = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: C2RustUnnamed_2 = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: C2RustUnnamed_2 = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: C2RustUnnamed_2 = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: C2RustUnnamed_2 = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: C2RustUnnamed_2 = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: C2RustUnnamed_2 = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: C2RustUnnamed_2 = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: C2RustUnnamed_2 = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: C2RustUnnamed_2 = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: C2RustUnnamed_2 = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: C2RustUnnamed_2 = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: C2RustUnnamed_2 = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: C2RustUnnamed_2 = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: C2RustUnnamed_2 = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: C2RustUnnamed_2 = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: C2RustUnnamed_2 = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: C2RustUnnamed_2 = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: C2RustUnnamed_2 = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: C2RustUnnamed_2 = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: C2RustUnnamed_2 = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: C2RustUnnamed_2 = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: C2RustUnnamed_2 = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: C2RustUnnamed_2 = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: C2RustUnnamed_2 = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: C2RustUnnamed_2 = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: C2RustUnnamed_2 = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: C2RustUnnamed_2 = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: C2RustUnnamed_2 = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: C2RustUnnamed_2 = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: C2RustUnnamed_2 = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: C2RustUnnamed_2 = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: C2RustUnnamed_2 = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: C2RustUnnamed_2 = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: C2RustUnnamed_2 = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: C2RustUnnamed_2 = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: C2RustUnnamed_2 = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: C2RustUnnamed_2 = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: C2RustUnnamed_2 = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: C2RustUnnamed_2 = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: C2RustUnnamed_2 = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: C2RustUnnamed_2 = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: C2RustUnnamed_2 = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: C2RustUnnamed_2 = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: C2RustUnnamed_2 = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: C2RustUnnamed_2 = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: C2RustUnnamed_2 = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: C2RustUnnamed_2 = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: C2RustUnnamed_2 = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: C2RustUnnamed_2 = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: C2RustUnnamed_2 = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: C2RustUnnamed_2 = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: C2RustUnnamed_2 = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: C2RustUnnamed_2 = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: C2RustUnnamed_2 = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: C2RustUnnamed_2 = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: C2RustUnnamed_2 = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: C2RustUnnamed_2 = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: C2RustUnnamed_2 = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: C2RustUnnamed_2 = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: C2RustUnnamed_2 = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: C2RustUnnamed_2 = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: C2RustUnnamed_2 = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: C2RustUnnamed_2 = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: C2RustUnnamed_2 = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: C2RustUnnamed_2 = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: C2RustUnnamed_2 = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: C2RustUnnamed_2 = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: C2RustUnnamed_2 = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: C2RustUnnamed_2 = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: C2RustUnnamed_2 = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: C2RustUnnamed_2 = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: C2RustUnnamed_2 = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: C2RustUnnamed_2 = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: C2RustUnnamed_2 = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: C2RustUnnamed_2 = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: C2RustUnnamed_2 = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: C2RustUnnamed_2 = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: C2RustUnnamed_2 = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: C2RustUnnamed_2 = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: C2RustUnnamed_2 = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: C2RustUnnamed_2 = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: C2RustUnnamed_2 = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: C2RustUnnamed_2 = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: C2RustUnnamed_2 = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: C2RustUnnamed_2 = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: C2RustUnnamed_2 = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: C2RustUnnamed_2 = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: C2RustUnnamed_2 = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: C2RustUnnamed_2 = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: C2RustUnnamed_2 = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: C2RustUnnamed_2 = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: C2RustUnnamed_2 = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: C2RustUnnamed_2 = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: C2RustUnnamed_2 = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: C2RustUnnamed_2 = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: C2RustUnnamed_2 = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: C2RustUnnamed_2 = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: C2RustUnnamed_2 = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: C2RustUnnamed_2 = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: C2RustUnnamed_2 = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: C2RustUnnamed_2 = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: C2RustUnnamed_2 = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: C2RustUnnamed_2 = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: C2RustUnnamed_2 = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: C2RustUnnamed_2 = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: C2RustUnnamed_2 = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: C2RustUnnamed_2 = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: C2RustUnnamed_2 = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: C2RustUnnamed_2 = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: C2RustUnnamed_2 = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: C2RustUnnamed_2 = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: C2RustUnnamed_2 = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: C2RustUnnamed_2 = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: C2RustUnnamed_2 = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: C2RustUnnamed_2 = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: C2RustUnnamed_2 = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: C2RustUnnamed_2 = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: C2RustUnnamed_2 = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: C2RustUnnamed_2 = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: C2RustUnnamed_2 = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: C2RustUnnamed_2 = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: C2RustUnnamed_2 = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: C2RustUnnamed_2 = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: C2RustUnnamed_2 = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: C2RustUnnamed_2 = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: C2RustUnnamed_2 = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: C2RustUnnamed_2 = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: C2RustUnnamed_2 = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: C2RustUnnamed_2 = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: C2RustUnnamed_2 = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: C2RustUnnamed_2 = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: C2RustUnnamed_2 = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: C2RustUnnamed_2 = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: C2RustUnnamed_2 = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: C2RustUnnamed_2 = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: C2RustUnnamed_2 = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: C2RustUnnamed_2 = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: C2RustUnnamed_2 = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: C2RustUnnamed_2 = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: C2RustUnnamed_2 = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: C2RustUnnamed_2 = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: C2RustUnnamed_2 = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: C2RustUnnamed_2 = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: C2RustUnnamed_2 = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: C2RustUnnamed_2 = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: C2RustUnnamed_2 = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: C2RustUnnamed_2 = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: C2RustUnnamed_2 = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: C2RustUnnamed_2 = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: C2RustUnnamed_2 = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: C2RustUnnamed_2 = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: C2RustUnnamed_2 = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: C2RustUnnamed_2 = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: C2RustUnnamed_2 = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: C2RustUnnamed_2 = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: C2RustUnnamed_2 = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: C2RustUnnamed_2 = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: C2RustUnnamed_2 = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: C2RustUnnamed_2 = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: C2RustUnnamed_2 = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: C2RustUnnamed_2 = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: C2RustUnnamed_2 = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: C2RustUnnamed_2 = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: C2RustUnnamed_2 = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: C2RustUnnamed_2 = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: C2RustUnnamed_2 = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: C2RustUnnamed_2 = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: C2RustUnnamed_2 = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: C2RustUnnamed_2 = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: C2RustUnnamed_2 = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: C2RustUnnamed_2 = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: C2RustUnnamed_2 = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: C2RustUnnamed_2 = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: C2RustUnnamed_2 = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: C2RustUnnamed_2 = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: C2RustUnnamed_2 = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: C2RustUnnamed_2 = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: C2RustUnnamed_2 = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: C2RustUnnamed_2 = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: C2RustUnnamed_2 = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: C2RustUnnamed_2 = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: C2RustUnnamed_2 = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: C2RustUnnamed_2 = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: C2RustUnnamed_2 = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: C2RustUnnamed_2 = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: C2RustUnnamed_2 = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: C2RustUnnamed_2 = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: C2RustUnnamed_2 = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: C2RustUnnamed_2 = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: C2RustUnnamed_2 = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: C2RustUnnamed_2 = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: C2RustUnnamed_2 = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: C2RustUnnamed_2 = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: C2RustUnnamed_2 = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: C2RustUnnamed_2 = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: C2RustUnnamed_2 = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: C2RustUnnamed_2 = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: C2RustUnnamed_2 = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: C2RustUnnamed_2 = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: C2RustUnnamed_2 = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: C2RustUnnamed_2 = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: C2RustUnnamed_2 = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: C2RustUnnamed_2 = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: C2RustUnnamed_2 = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: C2RustUnnamed_2 = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: C2RustUnnamed_2 = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: C2RustUnnamed_2 = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: C2RustUnnamed_2 = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: C2RustUnnamed_2 = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: C2RustUnnamed_2 = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: C2RustUnnamed_2 = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: C2RustUnnamed_2 = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: C2RustUnnamed_2 = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: C2RustUnnamed_2 = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: C2RustUnnamed_2 = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: C2RustUnnamed_2 = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: C2RustUnnamed_2 = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: C2RustUnnamed_2 = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: C2RustUnnamed_2 = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: C2RustUnnamed_2 = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: C2RustUnnamed_2 = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: C2RustUnnamed_2 = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: C2RustUnnamed_2 = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: C2RustUnnamed_2 = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: C2RustUnnamed_2 = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: C2RustUnnamed_2 = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: C2RustUnnamed_2 = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: C2RustUnnamed_2 = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: C2RustUnnamed_2 = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: C2RustUnnamed_2 = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: C2RustUnnamed_2 = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: C2RustUnnamed_2 = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: C2RustUnnamed_2 = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: C2RustUnnamed_2 = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: C2RustUnnamed_2 = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: C2RustUnnamed_2 = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: C2RustUnnamed_2 = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: C2RustUnnamed_2 = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: C2RustUnnamed_2 = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: C2RustUnnamed_2 = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: C2RustUnnamed_2 = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: C2RustUnnamed_2 = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: C2RustUnnamed_2 = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: C2RustUnnamed_2 = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: C2RustUnnamed_2 = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: C2RustUnnamed_2 = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: C2RustUnnamed_2 = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: C2RustUnnamed_2 = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: C2RustUnnamed_2 = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: C2RustUnnamed_2 = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: C2RustUnnamed_2 = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: C2RustUnnamed_2 = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: C2RustUnnamed_2 = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: C2RustUnnamed_2 = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: C2RustUnnamed_2 = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: C2RustUnnamed_2 = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: C2RustUnnamed_2 = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: C2RustUnnamed_2 = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: C2RustUnnamed_2 = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: C2RustUnnamed_2 = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: C2RustUnnamed_2 = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: C2RustUnnamed_2 = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: C2RustUnnamed_2 = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: C2RustUnnamed_2 = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: C2RustUnnamed_2 = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: C2RustUnnamed_2 = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: C2RustUnnamed_2 = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: C2RustUnnamed_2 = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: C2RustUnnamed_2 = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: C2RustUnnamed_2 = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: C2RustUnnamed_2 = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: C2RustUnnamed_2 = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: C2RustUnnamed_2 = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: C2RustUnnamed_2 = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: C2RustUnnamed_2 = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: C2RustUnnamed_2 = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: C2RustUnnamed_2 = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: C2RustUnnamed_2 = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: C2RustUnnamed_2 = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: C2RustUnnamed_2 = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: C2RustUnnamed_2 = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: C2RustUnnamed_2 = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: C2RustUnnamed_2 = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: C2RustUnnamed_2 = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: C2RustUnnamed_2 = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: C2RustUnnamed_2 = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: C2RustUnnamed_2 = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: C2RustUnnamed_2 = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: C2RustUnnamed_2 = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: C2RustUnnamed_2 = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: C2RustUnnamed_2 = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: C2RustUnnamed_2 = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: C2RustUnnamed_2 = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: C2RustUnnamed_2 = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: C2RustUnnamed_2 = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: C2RustUnnamed_2 = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: C2RustUnnamed_2 = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: C2RustUnnamed_2 = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: C2RustUnnamed_2 = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: C2RustUnnamed_2 = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: C2RustUnnamed_2 = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: C2RustUnnamed_2 = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: C2RustUnnamed_2 = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: C2RustUnnamed_2 = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: C2RustUnnamed_2 = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: C2RustUnnamed_2 = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: C2RustUnnamed_2 = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: C2RustUnnamed_2 = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: C2RustUnnamed_2 = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: C2RustUnnamed_2 = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: C2RustUnnamed_2 = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: C2RustUnnamed_2 = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: C2RustUnnamed_2 = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: C2RustUnnamed_2 = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: C2RustUnnamed_2 = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: C2RustUnnamed_2 = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: C2RustUnnamed_2 = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: C2RustUnnamed_2 = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: C2RustUnnamed_2 = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: C2RustUnnamed_2 = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: C2RustUnnamed_2 = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: C2RustUnnamed_2 = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: C2RustUnnamed_2 = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: C2RustUnnamed_2 = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: C2RustUnnamed_2 = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: C2RustUnnamed_2 = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: C2RustUnnamed_2 = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: C2RustUnnamed_2 = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: C2RustUnnamed_2 = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: C2RustUnnamed_2 = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: C2RustUnnamed_2 = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: C2RustUnnamed_2 = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: C2RustUnnamed_2 = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: C2RustUnnamed_2 = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: C2RustUnnamed_2 = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: C2RustUnnamed_2 = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: C2RustUnnamed_2 = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: C2RustUnnamed_2 = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: C2RustUnnamed_2 = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: C2RustUnnamed_2 = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: C2RustUnnamed_2 = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: C2RustUnnamed_2 = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: C2RustUnnamed_2 = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: C2RustUnnamed_2 = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: C2RustUnnamed_2 = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: C2RustUnnamed_2 = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: C2RustUnnamed_2 = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: C2RustUnnamed_2 = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: C2RustUnnamed_2 = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: C2RustUnnamed_2 = 1600;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: C2RustUnnamed_2 = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: C2RustUnnamed_2 = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: C2RustUnnamed_2 = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: C2RustUnnamed_2 = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: C2RustUnnamed_2 = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: C2RustUnnamed_2 = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: C2RustUnnamed_2 = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: C2RustUnnamed_2 = 1549;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: C2RustUnnamed_2 = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: C2RustUnnamed_2 = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: C2RustUnnamed_2 = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: C2RustUnnamed_2 = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: C2RustUnnamed_2 = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: C2RustUnnamed_2 = 1543;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: C2RustUnnamed_2 = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: C2RustUnnamed_2 = 1541;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: C2RustUnnamed_2 = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: C2RustUnnamed_2 = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: C2RustUnnamed_2 = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: C2RustUnnamed_2 = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: C2RustUnnamed_2 = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: C2RustUnnamed_2 = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: C2RustUnnamed_2 = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: C2RustUnnamed_2 = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: C2RustUnnamed_2 = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: C2RustUnnamed_2 = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: C2RustUnnamed_2 = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: C2RustUnnamed_2 = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: C2RustUnnamed_2 = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: C2RustUnnamed_2 = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: C2RustUnnamed_2 = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: C2RustUnnamed_2 = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: C2RustUnnamed_2 = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: C2RustUnnamed_2 = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: C2RustUnnamed_2 = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: C2RustUnnamed_2 = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: C2RustUnnamed_2 = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: C2RustUnnamed_2 = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: C2RustUnnamed_2 = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: C2RustUnnamed_2 = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: C2RustUnnamed_2 = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: C2RustUnnamed_2 = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: C2RustUnnamed_2 = 1514;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: C2RustUnnamed_2 = 1513;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: C2RustUnnamed_2 = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: C2RustUnnamed_2 = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: C2RustUnnamed_2 = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: C2RustUnnamed_2 = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: C2RustUnnamed_2 = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: C2RustUnnamed_2 = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: C2RustUnnamed_2 = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: C2RustUnnamed_2 = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: C2RustUnnamed_2 = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: C2RustUnnamed_2 = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: C2RustUnnamed_2 = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: C2RustUnnamed_2 = 1501;
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: C2RustUnnamed_2 = 1500;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: C2RustUnnamed_2 = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_2 = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_2 = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_2 = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_2 = 1400;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: C2RustUnnamed_2 = 1303;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: C2RustUnnamed_2 = 1302;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: C2RustUnnamed_2 = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: C2RustUnnamed_2 = 1300;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_2 = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: C2RustUnnamed_2 = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_2 = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_2 = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: C2RustUnnamed_2 = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: C2RustUnnamed_2 = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: C2RustUnnamed_2 = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_2 = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_2 = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: C2RustUnnamed_2 = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: C2RustUnnamed_2 = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: C2RustUnnamed_2 = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_2 = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: C2RustUnnamed_2 = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: C2RustUnnamed_2 = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_2 = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_2 = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_2 = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: C2RustUnnamed_2 = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_2 = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: C2RustUnnamed_2 = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: C2RustUnnamed_2 = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: C2RustUnnamed_2 = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: C2RustUnnamed_2 = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: C2RustUnnamed_2 = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: C2RustUnnamed_2 = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: C2RustUnnamed_2 = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: C2RustUnnamed_2 = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: C2RustUnnamed_2 = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: C2RustUnnamed_2 = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: C2RustUnnamed_2 = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: C2RustUnnamed_2 = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: C2RustUnnamed_2 = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: C2RustUnnamed_2 = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: C2RustUnnamed_2 = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: C2RustUnnamed_2 = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: C2RustUnnamed_2 = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: C2RustUnnamed_2 = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: C2RustUnnamed_2 = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: C2RustUnnamed_2 = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: C2RustUnnamed_2 = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: C2RustUnnamed_2 = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: C2RustUnnamed_2 = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: C2RustUnnamed_2 = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: C2RustUnnamed_2 = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: C2RustUnnamed_2 = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: C2RustUnnamed_2 = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: C2RustUnnamed_2 = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: C2RustUnnamed_2 = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: C2RustUnnamed_2 = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: C2RustUnnamed_2 = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: C2RustUnnamed_2 = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: C2RustUnnamed_2 = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: C2RustUnnamed_2 = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: C2RustUnnamed_2 = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: C2RustUnnamed_2 = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: C2RustUnnamed_2 = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: C2RustUnnamed_2 = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: C2RustUnnamed_2 = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: C2RustUnnamed_2 = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: C2RustUnnamed_2 = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: C2RustUnnamed_2 = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: C2RustUnnamed_2 = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: C2RustUnnamed_2 = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: C2RustUnnamed_2 = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: C2RustUnnamed_2 = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: C2RustUnnamed_2 = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: C2RustUnnamed_2 = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: C2RustUnnamed_2 = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: C2RustUnnamed_2 = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: C2RustUnnamed_2 = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: C2RustUnnamed_2 = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: C2RustUnnamed_2 = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: C2RustUnnamed_2 = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: C2RustUnnamed_2 = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: C2RustUnnamed_2 = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: C2RustUnnamed_2 = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: C2RustUnnamed_2 = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: C2RustUnnamed_2 = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: C2RustUnnamed_2 = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: C2RustUnnamed_2 = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: C2RustUnnamed_2 = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: C2RustUnnamed_2 = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: C2RustUnnamed_2 = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: C2RustUnnamed_2 = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: C2RustUnnamed_2 = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: C2RustUnnamed_2 = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: C2RustUnnamed_2 = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: C2RustUnnamed_2 = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: C2RustUnnamed_2 = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: C2RustUnnamed_2 = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: C2RustUnnamed_2 = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: C2RustUnnamed_2 = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: C2RustUnnamed_2 = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: C2RustUnnamed_2 = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: C2RustUnnamed_2 = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: C2RustUnnamed_2 = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: C2RustUnnamed_2 = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: C2RustUnnamed_2 = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: C2RustUnnamed_2 = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: C2RustUnnamed_2 = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: C2RustUnnamed_2 = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: C2RustUnnamed_2 = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: C2RustUnnamed_2 = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: C2RustUnnamed_2 = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: C2RustUnnamed_2 = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: C2RustUnnamed_2 = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: C2RustUnnamed_2 = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: C2RustUnnamed_2 = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: C2RustUnnamed_2 = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: C2RustUnnamed_2 = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: C2RustUnnamed_2 = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: C2RustUnnamed_2 = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: C2RustUnnamed_2 = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: C2RustUnnamed_2 = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: C2RustUnnamed_2 = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: C2RustUnnamed_2 = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: C2RustUnnamed_2 = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: C2RustUnnamed_2 = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: C2RustUnnamed_2 = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: C2RustUnnamed_2 = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: C2RustUnnamed_2 = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: C2RustUnnamed_2 = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: C2RustUnnamed_2 = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: C2RustUnnamed_2 = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: C2RustUnnamed_2 = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: C2RustUnnamed_2 = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: C2RustUnnamed_2 = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: C2RustUnnamed_2 = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: C2RustUnnamed_2 = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: C2RustUnnamed_2 = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: C2RustUnnamed_2 = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: C2RustUnnamed_2 = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: C2RustUnnamed_2 = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: C2RustUnnamed_2 = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: C2RustUnnamed_2 = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: C2RustUnnamed_2 = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: C2RustUnnamed_2 = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: C2RustUnnamed_2 = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: C2RustUnnamed_2 = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: C2RustUnnamed_2 = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: C2RustUnnamed_2 = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: C2RustUnnamed_2 = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: C2RustUnnamed_2 = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: C2RustUnnamed_2 = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: C2RustUnnamed_2 = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: C2RustUnnamed_2 = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: C2RustUnnamed_2 = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: C2RustUnnamed_2 = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: C2RustUnnamed_2 = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: C2RustUnnamed_2 = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: C2RustUnnamed_2 = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: C2RustUnnamed_2 = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: C2RustUnnamed_2 = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: C2RustUnnamed_2 = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: C2RustUnnamed_2 = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: C2RustUnnamed_2 = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: C2RustUnnamed_2 = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: C2RustUnnamed_2 = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: C2RustUnnamed_2 = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: C2RustUnnamed_2 = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: C2RustUnnamed_2 = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: C2RustUnnamed_2 = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: C2RustUnnamed_2 = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: C2RustUnnamed_2 = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: C2RustUnnamed_2 = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: C2RustUnnamed_2 = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: C2RustUnnamed_2 = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: C2RustUnnamed_2 = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: C2RustUnnamed_2 = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: C2RustUnnamed_2 = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: C2RustUnnamed_2 = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: C2RustUnnamed_2 = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: C2RustUnnamed_2 = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: C2RustUnnamed_2 = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: C2RustUnnamed_2 = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: C2RustUnnamed_2 = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: C2RustUnnamed_2 = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: C2RustUnnamed_2 = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: C2RustUnnamed_2 = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: C2RustUnnamed_2 = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: C2RustUnnamed_2 = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: C2RustUnnamed_2 = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: C2RustUnnamed_2 = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: C2RustUnnamed_2 = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: C2RustUnnamed_2 = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: C2RustUnnamed_2 = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: C2RustUnnamed_2 = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: C2RustUnnamed_2 = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: C2RustUnnamed_2 = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: C2RustUnnamed_2 = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_2 = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: C2RustUnnamed_2 = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: C2RustUnnamed_2 = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: C2RustUnnamed_2 = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: C2RustUnnamed_2 = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: C2RustUnnamed_2 = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: C2RustUnnamed_2 = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: C2RustUnnamed_2 = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: C2RustUnnamed_2 = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: C2RustUnnamed_2 = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: C2RustUnnamed_2 = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: C2RustUnnamed_2 = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: C2RustUnnamed_2 = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: C2RustUnnamed_2 = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: C2RustUnnamed_2 = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: C2RustUnnamed_2 = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: C2RustUnnamed_2 = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: C2RustUnnamed_2 = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: C2RustUnnamed_2 = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: C2RustUnnamed_2 = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: C2RustUnnamed_2 = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: C2RustUnnamed_2 = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: C2RustUnnamed_2 = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: C2RustUnnamed_2 = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: C2RustUnnamed_2 = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: C2RustUnnamed_2 = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: C2RustUnnamed_2 = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: C2RustUnnamed_2 = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: C2RustUnnamed_2 = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: C2RustUnnamed_2 = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: C2RustUnnamed_2 = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: C2RustUnnamed_2 = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: C2RustUnnamed_2 = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: C2RustUnnamed_2 = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: C2RustUnnamed_2 = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: C2RustUnnamed_2 = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: C2RustUnnamed_2 = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: C2RustUnnamed_2 = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: C2RustUnnamed_2 = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: C2RustUnnamed_2 = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: C2RustUnnamed_2 = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: C2RustUnnamed_2 = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: C2RustUnnamed_2 = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: C2RustUnnamed_2 = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: C2RustUnnamed_2 = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: C2RustUnnamed_2 = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: C2RustUnnamed_2 = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: C2RustUnnamed_2 = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: C2RustUnnamed_2 = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: C2RustUnnamed_2 = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: C2RustUnnamed_2 = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: C2RustUnnamed_2 = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: C2RustUnnamed_2 = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: C2RustUnnamed_2 = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: C2RustUnnamed_2 = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: C2RustUnnamed_2 = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: C2RustUnnamed_2 = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: C2RustUnnamed_2 = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: C2RustUnnamed_2 = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: C2RustUnnamed_2 = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: C2RustUnnamed_2 = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: C2RustUnnamed_2 = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: C2RustUnnamed_2 = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: C2RustUnnamed_2 = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: C2RustUnnamed_2 = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: C2RustUnnamed_2 = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: C2RustUnnamed_2 = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: C2RustUnnamed_2 = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: C2RustUnnamed_2 = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: C2RustUnnamed_2 = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: C2RustUnnamed_2 = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: C2RustUnnamed_2 = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: C2RustUnnamed_2 = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_2 = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: C2RustUnnamed_2 = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: C2RustUnnamed_2 = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: C2RustUnnamed_2 = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: C2RustUnnamed_2 = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: C2RustUnnamed_2 = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: C2RustUnnamed_2 = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: C2RustUnnamed_2 = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: C2RustUnnamed_2 = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: C2RustUnnamed_2 = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: C2RustUnnamed_2 = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: C2RustUnnamed_2 = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: C2RustUnnamed_2 = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: C2RustUnnamed_2 = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: C2RustUnnamed_2 = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: C2RustUnnamed_2 = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: C2RustUnnamed_2 = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: C2RustUnnamed_2 = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: C2RustUnnamed_2 = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: C2RustUnnamed_2 = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: C2RustUnnamed_2 = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: C2RustUnnamed_2 = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: C2RustUnnamed_2 = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: C2RustUnnamed_2 = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: C2RustUnnamed_2 = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: C2RustUnnamed_2 = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: C2RustUnnamed_2 = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: C2RustUnnamed_2 = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: C2RustUnnamed_2 = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: C2RustUnnamed_2 = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: C2RustUnnamed_2 = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: C2RustUnnamed_2 = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: C2RustUnnamed_2 = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: C2RustUnnamed_2 = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: C2RustUnnamed_2 = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: C2RustUnnamed_2 = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: C2RustUnnamed_2 = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: C2RustUnnamed_2 = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: C2RustUnnamed_2 = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: C2RustUnnamed_2 = 3;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: C2RustUnnamed_2 = 2;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_2 = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: C2RustUnnamed_2 = 0;
    use super::tree_h::{xmlNode, xmlNodePtr};
    extern "C" {
        #[c2rust::src_loc = "935:11"]
        pub fn __xmlSimpleError(
            domain: std::ffi::c_int,
            code: std::ffi::c_int,
            node: xmlNodePtr,
            msg: *const std::ffi::c_char,
            extra: *const std::ffi::c_char,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:66"]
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
    extern "C" {
        #[c2rust::src_loc = "62:11"]
        pub fn xmlParseURIRaw(str: *const std::ffi::c_char, raw: std::ffi::c_int) -> xmlURIPtr;
        #[c2rust::src_loc = "76:11"]
        pub fn xmlURIUnescapeString(
            str: *const std::ffi::c_char,
            len: std::ffi::c_int,
            target: *mut std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/nanoftp.h:67"]
pub mod nanoftp_h {
    #[c2rust::src_loc = "60:1"]
    pub type ftpListCallback = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const std::ffi::c_char,
            *const std::ffi::c_char,
            *const std::ffi::c_char,
            *const std::ffi::c_char,
            std::ffi::c_ulong,
            std::ffi::c_int,
            std::ffi::c_int,
            *const std::ffi::c_char,
            std::ffi::c_int,
            std::ffi::c_int,
            std::ffi::c_int,
        ) -> (),
    >;
    #[c2rust::src_loc = "74:1"]
    pub type ftpDataCallback = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, std::ffi::c_int) -> (),
    >;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:18"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "91:1"]
        pub fn __xmlIOErr(
            domain: std::ffi::c_int,
            code: std::ffi::c_int,
            extra: *const std::ffi::c_char,
        );
    }
}
#[c2rust::header_src = "/usr/include/string.h:21"]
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
        #[c2rust::src_loc = "156:1"]
        pub fn strcmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "159:1"]
        pub fn strncmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
            __n: size_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "246:1"]
        pub fn strchr(__s: *const std::ffi::c_char, __c: std::ffi::c_int) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:24"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "773:1"]
        pub fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
}
#[c2rust::header_src = "/usr/include/bits/byteswap.h:24"]
pub mod byteswap_h {
    #[inline]
    #[c2rust::src_loc = "33:1"]
    pub unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
        return (__bsx as std::ffi::c_int >> 8 as std::ffi::c_int & 0xff as std::ffi::c_int
            | (__bsx as std::ffi::c_int & 0xff as std::ffi::c_int) << 8 as std::ffi::c_int)
            as __uint16_t;
    }
    use super::types_h::__uint16_t;
}
#[c2rust::header_src = "/usr/include/sys/socket.h:30"]
pub mod sys_socket_h {
    use super::__stddef_size_t_h::size_t;
    use super::socket_h::sockaddr;
    use super::stdio_h::ssize_t;
    use super::unistd_h::socklen_t;
    extern "C" {
        #[c2rust::src_loc = "102:1"]
        pub fn socket(
            __domain: std::ffi::c_int,
            __type: std::ffi::c_int,
            __protocol: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "112:1"]
        pub fn bind(
            __fd: std::ffi::c_int,
            __addr: *const sockaddr,
            __len: socklen_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "116:1"]
        pub fn getsockname(
            __fd: std::ffi::c_int,
            __addr: *mut sockaddr,
            __len: *mut socklen_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "126:1"]
        pub fn connect(
            __fd: std::ffi::c_int,
            __addr: *const sockaddr,
            __len: socklen_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "138:1"]
        pub fn send(
            __fd: std::ffi::c_int,
            __buf: *const std::ffi::c_void,
            __n: size_t,
            __flags: std::ffi::c_int,
        ) -> ssize_t;
        #[c2rust::src_loc = "145:1"]
        pub fn recv(
            __fd: std::ffi::c_int,
            __buf: *mut std::ffi::c_void,
            __n: size_t,
            __flags: std::ffi::c_int,
        ) -> ssize_t;
        #[c2rust::src_loc = "296:1"]
        pub fn listen(__fd: std::ffi::c_int, __n: std::ffi::c_int) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/arpa/inet.h:36"]
pub mod inet_h {
    use super::unistd_h::socklen_t;
    extern "C" {
        #[c2rust::src_loc = "64:1"]
        pub fn inet_ntop(
            __af: std::ffi::c_int,
            __cp: *const std::ffi::c_void,
            __buf: *mut std::ffi::c_char,
            __len: socklen_t,
        ) -> *const std::ffi::c_char;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:63"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlStrdupFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "251:25"]
        pub static mut xmlMemStrdup: xmlStrdupFunc;
    }
}
pub use self::__stddef_size_t_h::size_t;
pub use self::byteswap_h::__bswap_16;
use self::dict_h::_xmlDict;
use self::globals_h::{xmlFree, xmlMalloc, xmlMemStrdup};
pub use self::in_h::{
    in6_addr, in_addr, in_addr_t, in_port_t, sockaddr_in, sockaddr_in6, C2RustUnnamed,
    C2RustUnnamed_0, IPPROTO_AH, IPPROTO_BEETPH, IPPROTO_COMP, IPPROTO_DCCP, IPPROTO_EGP,
    IPPROTO_ENCAP, IPPROTO_ESP, IPPROTO_ETHERNET, IPPROTO_GRE, IPPROTO_ICMP, IPPROTO_IDP,
    IPPROTO_IGMP, IPPROTO_IP, IPPROTO_IPIP, IPPROTO_IPV6, IPPROTO_L2TP, IPPROTO_MAX, IPPROTO_MPLS,
    IPPROTO_MPTCP, IPPROTO_MTP, IPPROTO_PIM, IPPROTO_PUP, IPPROTO_RAW, IPPROTO_RSVP, IPPROTO_SCTP,
    IPPROTO_SMC, IPPROTO_TCP, IPPROTO_TP, IPPROTO_UDP, IPPROTO_UDPLITE,
};
use self::inet_h::inet_ntop;
use self::libxml_h::__xmlIOErr;
pub use self::nanoftp_h::{ftpDataCallback, ftpListCallback};
pub use self::netdb_h::{addrinfo, freeaddrinfo, getaddrinfo, gethostbyname, hostent};
pub use self::select_h::{__fd_mask, fd_set, select};
pub use self::sockaddr_h::sa_family_t;
pub use self::socket_h::{sockaddr, sockaddr_storage};
pub use self::socket_type_h::{
    __socket_type, SOCK_CLOEXEC, SOCK_DCCP, SOCK_DGRAM, SOCK_NONBLOCK, SOCK_PACKET, SOCK_RAW,
    SOCK_RDM, SOCK_SEQPACKET, SOCK_STREAM,
};
pub use self::stdint_uintn_h::{uint16_t, uint32_t, uint8_t};
pub use self::stdio_h::{snprintf, sscanf, ssize_t};
use self::stdlib_h::getenv;
use self::string_h::{memcpy, memmove, memset, strchr, strcmp, strlen, strncmp};
pub use self::struct_timeval_h::timeval;
use self::sys_socket_h::{bind, connect, getsockname, listen, recv, send, socket};
pub use self::tree_h::{
    _xmlAttr, _xmlDoc, _xmlDtd, _xmlNode, _xmlNs, xmlAttributeType, xmlElementType, xmlNode,
    xmlNodePtr, xmlNs, xmlNsType, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF,
    XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE,
    XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
    XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE,
    XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::types_h::{
    __socklen_t, __ssize_t, __suseconds_t, __time_t, __uint16_t, __uint32_t, __uint8_t,
};
pub use self::unistd_h::{close, socklen_t};
pub use self::uri_h::{
    _xmlURI, xmlFreeURI, xmlParseURIRaw, xmlURI, xmlURIPtr, xmlURIUnescapeString,
};
pub use self::xmlerror_h::{
    C2RustUnnamed_1, C2RustUnnamed_2, __xmlSimpleError, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT,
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
    XML_ERR_ENTITY_PROCESSING, XML_ERR_EQUAL_REQUIRED, XML_ERR_EXTRA_CONTENT,
    XML_ERR_EXT_ENTITY_STANDALONE, XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_GT_REQUIRED,
    XML_ERR_HYPHEN_IN_COMMENT, XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR,
    XML_ERR_INVALID_CHARREF, XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING,
    XML_ERR_INVALID_HEX_CHARREF, XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED,
    XML_ERR_LITERAL_NOT_STARTED, XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE,
    XML_ERR_LT_REQUIRED, XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING,
    XML_ERR_MIXED_NOT_FINISHED, XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED,
    XML_ERR_NAME_TOO_LONG, XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NOTATION_NOT_FINISHED,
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
    XML_ERR_VERSION_MISSING, XML_ERR_XMLDECL_NOT_FINISHED, XML_ERR_XMLDECL_NOT_STARTED,
    XML_FROM_BUFFER, XML_FROM_C14N, XML_FROM_CATALOG, XML_FROM_CHECK, XML_FROM_DATATYPE,
    XML_FROM_DTD, XML_FROM_FTP, XML_FROM_HTML, XML_FROM_HTTP, XML_FROM_I18N, XML_FROM_IO,
    XML_FROM_MEMORY, XML_FROM_MODULE, XML_FROM_NAMESPACE, XML_FROM_NONE, XML_FROM_OUTPUT,
    XML_FROM_PARSER, XML_FROM_REGEXP, XML_FROM_RELAXNGP, XML_FROM_RELAXNGV, XML_FROM_SCHEMASP,
    XML_FROM_SCHEMASV, XML_FROM_SCHEMATRONV, XML_FROM_TREE, XML_FROM_URI, XML_FROM_VALID,
    XML_FROM_WRITER, XML_FROM_XINCLUDE, XML_FROM_XPATH, XML_FROM_XPOINTER, XML_FROM_XSLT,
    XML_FTP_ACCNT, XML_FTP_EPSV_ANSWER, XML_FTP_PASV_ANSWER, XML_FTP_URL_SYNTAX,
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlStrdupFunc};
pub use self::xmlstring_h::{xmlChar, xmlStrndup};
#[c2rust::src_loc = "114:1"]
pub type xmlNanoFTPCtxtPtr = *mut xmlNanoFTPCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "114:16"]
pub struct xmlNanoFTPCtxt {
    pub protocol: *mut std::ffi::c_char,
    pub hostname: *mut std::ffi::c_char,
    pub port: std::ffi::c_int,
    pub path: *mut std::ffi::c_char,
    pub user: *mut std::ffi::c_char,
    pub passwd: *mut std::ffi::c_char,
    pub ftpAddr: sockaddr_storage,
    pub passive: std::ffi::c_int,
    pub controlFd: std::ffi::c_int,
    pub dataFd: std::ffi::c_int,
    pub state: std::ffi::c_int,
    pub returnValue: std::ffi::c_int,
    pub controlBuf: [std::ffi::c_char; 1025],
    pub controlBufIndex: std::ffi::c_int,
    pub controlBufUsed: std::ffi::c_int,
    pub controlBufAnswer: std::ffi::c_int,
}
#[c2rust::src_loc = "110:9"]
pub const FTP_BUF_SIZE: std::ffi::c_int = 1024 as std::ffi::c_int;
#[c2rust::src_loc = "138:12"]
static mut initialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "139:14"]
static mut proxy: *mut std::ffi::c_char = 0 as *const std::ffi::c_char as *mut std::ffi::c_char;
#[c2rust::src_loc = "140:12"]
static mut proxyPort: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "141:14"]
static mut proxyUser: *mut std::ffi::c_char = 0 as *const std::ffi::c_char as *mut std::ffi::c_char;
#[c2rust::src_loc = "142:14"]
static mut proxyPasswd: *mut std::ffi::c_char =
    0 as *const std::ffi::c_char as *mut std::ffi::c_char;
#[c2rust::src_loc = "143:12"]
static mut proxyType: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "146:1"]
unsafe extern "C" fn have_ipv6() -> std::ffi::c_int {
    let mut s: std::ffi::c_int = 0;
    s = socket(
        10 as std::ffi::c_int,
        SOCK_STREAM as std::ffi::c_int,
        0 as std::ffi::c_int,
    );
    if s != -(1 as std::ffi::c_int) {
        close(s);
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "165:1"]
unsafe extern "C" fn xmlFTPErrMemory(mut extra: *const std::ffi::c_char) {
    __xmlSimpleError(
        XML_FROM_FTP as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        0 as xmlNodePtr,
        0 as *const std::ffi::c_char,
        extra,
    );
}
#[no_mangle]
#[c2rust::src_loc = "179:1"]
pub unsafe extern "C" fn xmlNanoFTPInit() {
    let mut env: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if initialized != 0 {
        return;
    }
    proxyPort = 21 as std::ffi::c_int;
    env = getenv(b"no_proxy\0" as *const u8 as *const std::ffi::c_char);
    if !env.is_null()
        && (*env.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '*' as i32
            && *env.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int)
    {
        return;
    }
    env = getenv(b"ftp_proxy\0" as *const u8 as *const std::ffi::c_char);
    if !env.is_null() {
        xmlNanoFTPScanProxy(env);
    } else {
        env = getenv(b"FTP_PROXY\0" as *const u8 as *const std::ffi::c_char);
        if !env.is_null() {
            xmlNanoFTPScanProxy(env);
        }
    }
    env = getenv(b"ftp_proxy_user\0" as *const u8 as *const std::ffi::c_char);
    if !env.is_null() {
        proxyUser = xmlMemStrdup.expect("non-null function pointer")(env);
    }
    env = getenv(b"ftp_proxy_password\0" as *const u8 as *const std::ffi::c_char);
    if !env.is_null() {
        proxyPasswd = xmlMemStrdup.expect("non-null function pointer")(env);
    }
    initialized = 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "224:1"]
pub unsafe extern "C" fn xmlNanoFTPCleanup() {
    if !proxy.is_null() {
        xmlFree.expect("non-null function pointer")(proxy as *mut std::ffi::c_void);
        proxy = 0 as *mut std::ffi::c_char;
    }
    if !proxyUser.is_null() {
        xmlFree.expect("non-null function pointer")(proxyUser as *mut std::ffi::c_void);
        proxyUser = 0 as *mut std::ffi::c_char;
    }
    if !proxyPasswd.is_null() {
        xmlFree.expect("non-null function pointer")(proxyPasswd as *mut std::ffi::c_void);
        proxyPasswd = 0 as *mut std::ffi::c_char;
    }
    initialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "258:1"]
pub unsafe extern "C" fn xmlNanoFTPProxy(
    mut host: *const std::ffi::c_char,
    mut port: std::ffi::c_int,
    mut user: *const std::ffi::c_char,
    mut passwd: *const std::ffi::c_char,
    mut type_0: std::ffi::c_int,
) {
    if !proxy.is_null() {
        xmlFree.expect("non-null function pointer")(proxy as *mut std::ffi::c_void);
        proxy = 0 as *mut std::ffi::c_char;
    }
    if !proxyUser.is_null() {
        xmlFree.expect("non-null function pointer")(proxyUser as *mut std::ffi::c_void);
        proxyUser = 0 as *mut std::ffi::c_char;
    }
    if !proxyPasswd.is_null() {
        xmlFree.expect("non-null function pointer")(proxyPasswd as *mut std::ffi::c_void);
        proxyPasswd = 0 as *mut std::ffi::c_char;
    }
    if !host.is_null() {
        proxy = xmlMemStrdup.expect("non-null function pointer")(host);
    }
    if !user.is_null() {
        proxyUser = xmlMemStrdup.expect("non-null function pointer")(user);
    }
    if !passwd.is_null() {
        proxyPasswd = xmlMemStrdup.expect("non-null function pointer")(passwd);
    }
    proxyPort = port;
    proxyType = type_0;
}
#[c2rust::src_loc = "292:1"]
unsafe extern "C" fn xmlNanoFTPScanURL(
    mut ctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
) {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    if !((*ctxt).protocol).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).protocol as *mut std::ffi::c_void);
        (*ctxt).protocol = 0 as *mut std::ffi::c_char;
    }
    if !((*ctxt).hostname).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).hostname as *mut std::ffi::c_void);
        (*ctxt).hostname = 0 as *mut std::ffi::c_char;
    }
    if !((*ctxt).path).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).path as *mut std::ffi::c_void);
        (*ctxt).path = 0 as *mut std::ffi::c_char;
    }
    if URL.is_null() {
        return;
    }
    uri = xmlParseURIRaw(URL, 1 as std::ffi::c_int);
    if uri.is_null() {
        return;
    }
    if ((*uri).scheme).is_null() || ((*uri).server).is_null() {
        xmlFreeURI(uri);
        return;
    }
    (*ctxt).protocol = xmlMemStrdup.expect("non-null function pointer")((*uri).scheme);
    (*ctxt).hostname = xmlMemStrdup.expect("non-null function pointer")((*uri).server);
    if !((*uri).path).is_null() {
        (*ctxt).path = xmlMemStrdup.expect("non-null function pointer")((*uri).path);
    } else {
        (*ctxt).path = xmlMemStrdup.expect("non-null function pointer")(
            b"/\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if (*uri).port != 0 as std::ffi::c_int {
        (*ctxt).port = (*uri).port;
    }
    if !((*uri).user).is_null() {
        let mut cptr: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
        cptr = strchr((*uri).user, ':' as i32);
        if cptr.is_null() {
            (*ctxt).user = xmlMemStrdup.expect("non-null function pointer")((*uri).user);
        } else {
            (*ctxt).user = xmlStrndup(
                (*uri).user as *mut xmlChar,
                cptr.offset_from((*uri).user) as std::ffi::c_long as std::ffi::c_int,
            ) as *mut std::ffi::c_char;
            (*ctxt).passwd = xmlMemStrdup.expect("non-null function pointer")(
                cptr.offset(1 as std::ffi::c_int as isize),
            );
        }
    }
    xmlFreeURI(uri);
}
#[no_mangle]
#[c2rust::src_loc = "361:1"]
pub unsafe extern "C" fn xmlNanoFTPUpdateURL(
    mut ctx: *mut std::ffi::c_void,
    mut URL: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    if URL.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).protocol).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).hostname).is_null() {
        return -(1 as std::ffi::c_int);
    }
    uri = xmlParseURIRaw(URL, 1 as std::ffi::c_int);
    if uri.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*uri).scheme).is_null() || ((*uri).server).is_null() {
        xmlFreeURI(uri);
        return -(1 as std::ffi::c_int);
    }
    if strcmp((*ctxt).protocol, (*uri).scheme) != 0
        || strcmp((*ctxt).hostname, (*uri).server) != 0
        || (*uri).port != 0 as std::ffi::c_int && (*ctxt).port != (*uri).port
    {
        xmlFreeURI(uri);
        return -(1 as std::ffi::c_int);
    }
    if (*uri).port != 0 as std::ffi::c_int {
        (*ctxt).port = (*uri).port;
    }
    if !((*ctxt).path).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).path as *mut std::ffi::c_void);
        (*ctxt).path = 0 as *mut std::ffi::c_char;
    }
    if ((*uri).path).is_null() {
        (*ctxt).path = xmlMemStrdup.expect("non-null function pointer")(
            b"/\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        (*ctxt).path = xmlMemStrdup.expect("non-null function pointer")((*uri).path);
    }
    xmlFreeURI(uri);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "418:1"]
pub unsafe extern "C" fn xmlNanoFTPScanProxy(mut URL: *const std::ffi::c_char) {
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    if !proxy.is_null() {
        xmlFree.expect("non-null function pointer")(proxy as *mut std::ffi::c_void);
        proxy = 0 as *mut std::ffi::c_char;
    }
    proxyPort = 0 as std::ffi::c_int;
    if URL.is_null() {
        return;
    }
    uri = xmlParseURIRaw(URL, 1 as std::ffi::c_int);
    if uri.is_null()
        || ((*uri).scheme).is_null()
        || strcmp(
            (*uri).scheme,
            b"ftp\0" as *const u8 as *const std::ffi::c_char,
        ) != 0
        || ((*uri).server).is_null()
    {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            XML_FTP_URL_SYNTAX as std::ffi::c_int,
            b"Syntax Error\n\0" as *const u8 as *const std::ffi::c_char,
        );
        if !uri.is_null() {
            xmlFreeURI(uri);
        }
        return;
    }
    proxy = xmlMemStrdup.expect("non-null function pointer")((*uri).server);
    if (*uri).port != 0 as std::ffi::c_int {
        proxyPort = (*uri).port;
    }
    xmlFreeURI(uri);
}
#[no_mangle]
#[c2rust::src_loc = "463:1"]
pub unsafe extern "C" fn xmlNanoFTPNewCtxt(
    mut URL: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    let mut ret: xmlNanoFTPCtxtPtr = 0 as *mut xmlNanoFTPCtxt;
    let mut unescaped: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlNanoFTPCtxt>() as size_t
    ) as xmlNanoFTPCtxtPtr;
    if ret.is_null() {
        xmlFTPErrMemory(b"allocating FTP context\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut std::ffi::c_void;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNanoFTPCtxt>() as size_t,
    );
    (*ret).port = 21 as std::ffi::c_int;
    (*ret).passive = 1 as std::ffi::c_int;
    (*ret).returnValue = 0 as std::ffi::c_int;
    (*ret).controlBufIndex = 0 as std::ffi::c_int;
    (*ret).controlBufUsed = 0 as std::ffi::c_int;
    (*ret).controlFd = -(1 as std::ffi::c_int);
    unescaped = xmlURIUnescapeString(URL, 0 as std::ffi::c_int, 0 as *mut std::ffi::c_char);
    if !unescaped.is_null() {
        xmlNanoFTPScanURL(ret as *mut std::ffi::c_void, unescaped);
        xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
    } else if !URL.is_null() {
        xmlNanoFTPScanURL(ret as *mut std::ffi::c_void, URL);
    }
    return ret as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "499:1"]
pub unsafe extern "C" fn xmlNanoFTPFreeCtxt(mut ctx: *mut std::ffi::c_void) {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).hostname).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).hostname as *mut std::ffi::c_void);
    }
    if !((*ctxt).protocol).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).protocol as *mut std::ffi::c_void);
    }
    if !((*ctxt).path).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).path as *mut std::ffi::c_void);
    }
    if !((*ctxt).user).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).user as *mut std::ffi::c_void);
    }
    if !((*ctxt).passwd).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).passwd as *mut std::ffi::c_void);
    }
    (*ctxt).passive = 1 as std::ffi::c_int;
    if (*ctxt).controlFd != -(1 as std::ffi::c_int) {
        close((*ctxt).controlFd);
    }
    (*ctxt).controlFd = -(1 as std::ffi::c_int);
    (*ctxt).controlBufIndex = -(1 as std::ffi::c_int);
    (*ctxt).controlBufUsed = -(1 as std::ffi::c_int);
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "527:1"]
unsafe extern "C" fn xmlNanoFTPParseResponse(
    mut buf: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut val: std::ffi::c_int = 0 as std::ffi::c_int;
    if len < 3 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if *buf as std::ffi::c_int >= '0' as i32 && *buf as std::ffi::c_int <= '9' as i32 {
        val = val * 10 as std::ffi::c_int + (*buf as std::ffi::c_int - '0' as i32);
    } else {
        return 0 as std::ffi::c_int;
    }
    buf = buf.offset(1);
    buf;
    if *buf as std::ffi::c_int >= '0' as i32 && *buf as std::ffi::c_int <= '9' as i32 {
        val = val * 10 as std::ffi::c_int + (*buf as std::ffi::c_int - '0' as i32);
    } else {
        return 0 as std::ffi::c_int;
    }
    buf = buf.offset(1);
    buf;
    if *buf as std::ffi::c_int >= '0' as i32 && *buf as std::ffi::c_int <= '9' as i32 {
        val = val * 10 as std::ffi::c_int + (*buf as std::ffi::c_int - '0' as i32);
    } else {
        return 0 as std::ffi::c_int;
    }
    buf = buf.offset(1);
    buf;
    if *buf as std::ffi::c_int == '-' as i32 {
        return -val;
    }
    return val;
}
#[c2rust::src_loc = "559:1"]
unsafe extern "C" fn xmlNanoFTPGetMore(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut len: std::ffi::c_int = 0;
    let mut size: std::ffi::c_int = 0;
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).controlBufIndex < 0 as std::ffi::c_int || (*ctxt).controlBufIndex > FTP_BUF_SIZE {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).controlBufUsed < 0 as std::ffi::c_int || (*ctxt).controlBufUsed > FTP_BUF_SIZE {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).controlBufIndex > (*ctxt).controlBufUsed {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).controlBufIndex > 0 as std::ffi::c_int {
        memmove(
            &mut *((*ctxt).controlBuf)
                .as_mut_ptr()
                .offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
                as *mut std::ffi::c_void,
            &mut *((*ctxt).controlBuf)
                .as_mut_ptr()
                .offset((*ctxt).controlBufIndex as isize) as *mut std::ffi::c_char
                as *const std::ffi::c_void,
            ((*ctxt).controlBufUsed - (*ctxt).controlBufIndex) as size_t,
        );
        (*ctxt).controlBufUsed -= (*ctxt).controlBufIndex;
        (*ctxt).controlBufIndex = 0 as std::ffi::c_int;
    }
    size = FTP_BUF_SIZE - (*ctxt).controlBufUsed;
    if size == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    len = recv(
        (*ctxt).controlFd,
        &mut *((*ctxt).controlBuf)
            .as_mut_ptr()
            .offset((*ctxt).controlBufIndex as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        size as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if len < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"recv failed\0" as *const u8 as *const std::ffi::c_char,
        );
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).controlBufUsed += len;
    (*ctxt).controlBuf[(*ctxt).controlBufUsed as usize] = 0 as std::ffi::c_char;
    return len;
}
#[c2rust::src_loc = "639:1"]
unsafe extern "C" fn xmlNanoFTPReadResponse(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut ptr: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut end: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut cur: std::ffi::c_int = -(1 as std::ffi::c_int);
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    '_get_more: loop {
        len = xmlNanoFTPGetMore(ctx);
        if len < 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        if (*ctxt).controlBufUsed == 0 as std::ffi::c_int && len == 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        ptr = &mut *((*ctxt).controlBuf)
            .as_mut_ptr()
            .offset((*ctxt).controlBufIndex as isize) as *mut std::ffi::c_char;
        end = &mut *((*ctxt).controlBuf)
            .as_mut_ptr()
            .offset((*ctxt).controlBufUsed as isize) as *mut std::ffi::c_char;
        while ptr < end {
            cur = xmlNanoFTPParseResponse(
                ptr,
                end.offset_from(ptr) as std::ffi::c_long as std::ffi::c_int,
            );
            if cur > 0 as std::ffi::c_int {
                res = cur;
                ptr = ptr.offset(3 as std::ffi::c_int as isize);
                (*ctxt).controlBufAnswer = ptr.offset_from(((*ctxt).controlBuf).as_mut_ptr())
                    as std::ffi::c_long
                    as std::ffi::c_int;
                while ptr < end && *ptr as std::ffi::c_int != '\n' as i32 {
                    ptr = ptr.offset(1);
                    ptr;
                }
                if *ptr as std::ffi::c_int == '\n' as i32 {
                    ptr = ptr.offset(1);
                    ptr;
                }
                if *ptr as std::ffi::c_int == '\r' as i32 {
                    ptr = ptr.offset(1);
                    ptr;
                }
                break;
            } else {
                while ptr < end && *ptr as std::ffi::c_int != '\n' as i32 {
                    ptr = ptr.offset(1);
                    ptr;
                }
                if ptr >= end {
                    (*ctxt).controlBufIndex = (*ctxt).controlBufUsed;
                    continue '_get_more;
                } else if *ptr as std::ffi::c_int != '\r' as i32 {
                    ptr = ptr.offset(1);
                    ptr;
                }
            }
        }
        if !(res < 0 as std::ffi::c_int) {
            break;
        }
    }
    (*ctxt).controlBufIndex =
        ptr.offset_from(((*ctxt).controlBuf).as_mut_ptr()) as std::ffi::c_long as std::ffi::c_int;
    return res / 100 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "712:1"]
pub unsafe extern "C" fn xmlNanoFTPGetResponse(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0;
    res = xmlNanoFTPReadResponse(ctx);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "729:1"]
pub unsafe extern "C" fn xmlNanoFTPCheckResponse(
    mut ctx: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut rfd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    tv.tv_sec = 0 as __time_t;
    tv.tv_usec = 0 as __suseconds_t;
    let mut __i: std::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = &mut rfd;
    __i = 0 as std::ffi::c_uint;
    while (__i as std::ffi::c_ulong)
        < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
    {
        (*__arr).__fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
        __i;
    }
    rfd.__fds_bits[((*ctxt).controlFd
        / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as usize] |= ((1 as std::ffi::c_ulong)
        << (*ctxt).controlFd
            % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as __fd_mask;
    match select(
        (*ctxt).controlFd + 1 as std::ffi::c_int,
        &mut rfd,
        0 as *mut fd_set,
        0 as *mut fd_set,
        &mut tv,
    ) {
        0 => return 0 as std::ffi::c_int,
        -1 => {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"select\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        _ => {}
    }
    return xmlNanoFTPReadResponse(ctx);
}
#[c2rust::src_loc = "756:1"]
unsafe extern "C" fn xmlNanoFTPSendUser(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 200] = [0; 200];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    if ((*ctxt).user).is_null() {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
            b"USER anonymous\r\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
            b"USER %s\r\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).user,
        );
    }
    buf[(::core::mem::size_of::<[std::ffi::c_char; 200]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return res;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "784:1"]
unsafe extern "C" fn xmlNanoFTPSendPasswd(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 200] = [0; 200];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    if ((*ctxt).passwd).is_null() {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
            b"PASS anonymous@\r\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
            b"PASS %s\r\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).passwd,
        );
    }
    buf[(::core::mem::size_of::<[std::ffi::c_char; 200]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return res;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "818:1"]
pub unsafe extern "C" fn xmlNanoFTPQuit(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 200] = [0; 200];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    snprintf(
        buf.as_mut_ptr(),
        ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
        b"QUIT\r\n\0" as *const u8 as *const std::ffi::c_char,
    );
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return res;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "848:1"]
pub unsafe extern "C" fn xmlNanoFTPConnect(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut hp: *mut hostent = 0 as *mut hostent;
    let mut port: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    let mut addrlen: std::ffi::c_int = ::core::mem::size_of::<sockaddr_in>() as std::ffi::c_int;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).hostname).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !proxy.is_null() {
        port = proxyPort;
    } else {
        port = (*ctxt).port;
    }
    if port == 0 as std::ffi::c_int {
        port = 21 as std::ffi::c_int;
    }
    memset(
        &mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<sockaddr_storage>() as size_t,
    );
    if have_ipv6() != 0 {
        let mut hints: addrinfo = addrinfo {
            ai_flags: 0,
            ai_family: 0,
            ai_socktype: 0,
            ai_protocol: 0,
            ai_addrlen: 0,
            ai_addr: 0 as *mut sockaddr,
            ai_canonname: 0 as *mut std::ffi::c_char,
            ai_next: 0 as *mut addrinfo,
        };
        let mut tmp: *mut addrinfo = 0 as *mut addrinfo;
        let mut result: *mut addrinfo = 0 as *mut addrinfo;
        result = 0 as *mut addrinfo;
        memset(
            &mut hints as *mut addrinfo as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<addrinfo>() as size_t,
        );
        hints.ai_socktype = SOCK_STREAM as std::ffi::c_int;
        if !proxy.is_null() {
            if getaddrinfo(proxy, 0 as *const std::ffi::c_char, &mut hints, &mut result)
                != 0 as std::ffi::c_int
            {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    0 as std::ffi::c_int,
                    b"getaddrinfo failed\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
        } else if getaddrinfo(
            (*ctxt).hostname,
            0 as *const std::ffi::c_char,
            &mut hints,
            &mut result,
        ) != 0 as std::ffi::c_int
        {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"getaddrinfo failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        tmp = result;
        while !tmp.is_null() {
            if (*tmp).ai_family == 2 as std::ffi::c_int || (*tmp).ai_family == 10 as std::ffi::c_int
            {
                break;
            }
            tmp = (*tmp).ai_next;
        }
        if tmp.is_null() {
            if !result.is_null() {
                freeaddrinfo(result);
            }
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"getaddrinfo failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if (*tmp).ai_addrlen as size_t > ::core::mem::size_of::<sockaddr_storage>() as size_t {
            if !result.is_null() {
                freeaddrinfo(result);
            }
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"gethostbyname address mismatch\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if (*tmp).ai_family == 10 as std::ffi::c_int {
            memcpy(
                &mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut std::ffi::c_void,
                (*tmp).ai_addr as *const std::ffi::c_void,
                (*tmp).ai_addrlen as size_t,
            );
            (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_port =
                __bswap_16(port as __uint16_t) as in_port_t;
            (*ctxt).controlFd = socket(
                10 as std::ffi::c_int,
                SOCK_STREAM as std::ffi::c_int,
                0 as std::ffi::c_int,
            );
        } else {
            memcpy(
                &mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut std::ffi::c_void,
                (*tmp).ai_addr as *const std::ffi::c_void,
                (*tmp).ai_addrlen as size_t,
            );
            (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_port =
                __bswap_16(port as __uint16_t) as in_port_t;
            (*ctxt).controlFd = socket(
                2 as std::ffi::c_int,
                SOCK_STREAM as std::ffi::c_int,
                0 as std::ffi::c_int,
            );
        }
        addrlen = (*tmp).ai_addrlen as std::ffi::c_int;
        freeaddrinfo(result);
    } else {
        if !proxy.is_null() {
            hp = gethostbyname(proxy);
        } else {
            hp = gethostbyname((*ctxt).hostname);
        }
        if hp.is_null() {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"gethostbyname failed\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if (*hp).h_length as std::ffi::c_uint as std::ffi::c_ulong
            > ::core::mem::size_of::<in_addr>() as std::ffi::c_ulong
        {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"gethostbyname address mismatch\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_family =
            2 as sa_family_t;
        memcpy(
            &mut (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_addr
                as *mut in_addr as *mut std::ffi::c_void,
            *((*hp).h_addr_list).offset(0 as std::ffi::c_int as isize) as *const std::ffi::c_void,
            (*hp).h_length as size_t,
        );
        (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_port =
            __bswap_16(port as __uint16_t) as std::ffi::c_ushort as in_port_t;
        (*ctxt).controlFd = socket(
            2 as std::ffi::c_int,
            SOCK_STREAM as std::ffi::c_int,
            0 as std::ffi::c_int,
        );
        addrlen = ::core::mem::size_of::<sockaddr_in>() as std::ffi::c_int;
    }
    if (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"socket failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if connect(
        (*ctxt).controlFd,
        &mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr,
        addrlen as socklen_t,
    ) < 0 as std::ffi::c_int
    {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Failed to create a connection\0" as *const u8 as *const std::ffi::c_char,
        );
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
    if res != 2 as std::ffi::c_int {
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    if !proxy.is_null() {
        let mut len: std::ffi::c_int = 0;
        let mut buf: [std::ffi::c_char; 400] = [0; 400];
        if !proxyUser.is_null() {
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                b"USER %s\r\n\0" as *const u8 as *const std::ffi::c_char,
                proxyUser,
            );
            buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
                .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
            len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
            res = send(
                (*ctxt).controlFd,
                buf.as_mut_ptr() as *const std::ffi::c_void,
                len as size_t,
                0 as std::ffi::c_int,
            ) as std::ffi::c_int;
            if res < 0 as std::ffi::c_int {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    0 as std::ffi::c_int,
                    b"send failed\0" as *const u8 as *const std::ffi::c_char,
                );
                close((*ctxt).controlFd);
                (*ctxt).controlFd = -(1 as std::ffi::c_int);
                return res;
            }
            res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
            let mut current_block_118: u64;
            match res {
                2 => {
                    if proxyPasswd.is_null() {
                        current_block_118 = 7072655752890836508;
                    } else {
                        current_block_118 = 15510737556789092982;
                    }
                }
                3 => {
                    current_block_118 = 15510737556789092982;
                }
                1 => {
                    current_block_118 = 7072655752890836508;
                }
                4 | 5 | -1 | _ => {
                    close((*ctxt).controlFd);
                    (*ctxt).controlFd = -(1 as std::ffi::c_int);
                    return -(1 as std::ffi::c_int);
                }
            }
            match current_block_118 {
                15510737556789092982 => {
                    if !proxyPasswd.is_null() {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"PASS %s\r\n\0" as *const u8 as *const std::ffi::c_char,
                            proxyPasswd,
                        );
                    } else {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"PASS anonymous@\r\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    }
                    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
                    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
                    res = send(
                        (*ctxt).controlFd,
                        buf.as_mut_ptr() as *const std::ffi::c_void,
                        len as size_t,
                        0 as std::ffi::c_int,
                    ) as std::ffi::c_int;
                    if res < 0 as std::ffi::c_int {
                        __xmlIOErr(
                            XML_FROM_FTP as std::ffi::c_int,
                            0 as std::ffi::c_int,
                            b"send failed\0" as *const u8 as *const std::ffi::c_char,
                        );
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return res;
                    }
                    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
                    if res > 3 as std::ffi::c_int {
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return -(1 as std::ffi::c_int);
                    }
                }
                _ => {}
            }
        }
        's_698: {
            let mut current_block_186: u64;
            match proxyType {
                0 | 1 => {
                    snprintf(
                        buf.as_mut_ptr(),
                        ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                        b"SITE %s\r\n\0" as *const u8 as *const std::ffi::c_char,
                        (*ctxt).hostname,
                    );
                    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
                    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
                    res = send(
                        (*ctxt).controlFd,
                        buf.as_mut_ptr() as *const std::ffi::c_void,
                        len as size_t,
                        0 as std::ffi::c_int,
                    ) as std::ffi::c_int;
                    if res < 0 as std::ffi::c_int {
                        __xmlIOErr(
                            XML_FROM_FTP as std::ffi::c_int,
                            0 as std::ffi::c_int,
                            b"send failed\0" as *const u8 as *const std::ffi::c_char,
                        );
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return res;
                    }
                    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
                    if res == 2 as std::ffi::c_int {
                        proxyType = 1 as std::ffi::c_int;
                        break 's_698;
                    } else if proxyType == 1 as std::ffi::c_int {
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return -(1 as std::ffi::c_int);
                    }
                    current_block_186 = 15824976786099333667;
                }
                2 => {
                    current_block_186 = 15824976786099333667;
                }
                3 | _ => {
                    current_block_186 = 7741864309760715086;
                }
            }
            match current_block_186 {
                15824976786099333667 => {
                    if ((*ctxt).user).is_null() {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"USER anonymous@%s\r\n\0" as *const u8 as *const std::ffi::c_char,
                            (*ctxt).hostname,
                        );
                    } else {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"USER %s@%s\r\n\0" as *const u8 as *const std::ffi::c_char,
                            (*ctxt).user,
                            (*ctxt).hostname,
                        );
                    }
                    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
                    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
                    res = send(
                        (*ctxt).controlFd,
                        buf.as_mut_ptr() as *const std::ffi::c_void,
                        len as size_t,
                        0 as std::ffi::c_int,
                    ) as std::ffi::c_int;
                    if res < 0 as std::ffi::c_int {
                        __xmlIOErr(
                            XML_FROM_FTP as std::ffi::c_int,
                            0 as std::ffi::c_int,
                            b"send failed\0" as *const u8 as *const std::ffi::c_char,
                        );
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return res;
                    }
                    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
                    if res == 1 as std::ffi::c_int || res == 2 as std::ffi::c_int {
                        proxyType = 2 as std::ffi::c_int;
                        return 0 as std::ffi::c_int;
                    }
                    if ((*ctxt).passwd).is_null() {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"PASS anonymous@\r\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    } else {
                        snprintf(
                            buf.as_mut_ptr(),
                            ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
                            b"PASS %s\r\n\0" as *const u8 as *const std::ffi::c_char,
                            (*ctxt).passwd,
                        );
                    }
                    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
                    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
                    res = send(
                        (*ctxt).controlFd,
                        buf.as_mut_ptr() as *const std::ffi::c_void,
                        len as size_t,
                        0 as std::ffi::c_int,
                    ) as std::ffi::c_int;
                    if res < 0 as std::ffi::c_int {
                        __xmlIOErr(
                            XML_FROM_FTP as std::ffi::c_int,
                            0 as std::ffi::c_int,
                            b"send failed\0" as *const u8 as *const std::ffi::c_char,
                        );
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return res;
                    }
                    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
                    if res == 1 as std::ffi::c_int || res == 2 as std::ffi::c_int {
                        proxyType = 2 as std::ffi::c_int;
                        return 0 as std::ffi::c_int;
                    }
                    if proxyType == 2 as std::ffi::c_int {
                        close((*ctxt).controlFd);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        (*ctxt).controlFd = -(1 as std::ffi::c_int);
                        return -(1 as std::ffi::c_int);
                    }
                }
                _ => {}
            }
            close((*ctxt).controlFd);
            (*ctxt).controlFd = -(1 as std::ffi::c_int);
            (*ctxt).controlFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
    }
    res = xmlNanoFTPSendUser(ctxt as *mut std::ffi::c_void);
    if res < 0 as std::ffi::c_int {
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
    match res {
        2 => return 0 as std::ffi::c_int,
        3 => {}
        1 | 4 | 5 | -1 | _ => {
            close((*ctxt).controlFd);
            (*ctxt).controlFd = -(1 as std::ffi::c_int);
            (*ctxt).controlFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
    }
    res = xmlNanoFTPSendPasswd(ctxt as *mut std::ffi::c_void);
    if res < 0 as std::ffi::c_int {
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
    's_825: {
        match res {
            2 => {
                break 's_825;
            }
            3 => {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    XML_FTP_ACCNT as std::ffi::c_int,
                    b"FTP server asking for ACCNT on anonymous\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            1 | 4 | 5 | -1 | _ => {}
        }
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1236:1"]
pub unsafe extern "C" fn xmlNanoFTPConnectTo(
    mut server: *const std::ffi::c_char,
    mut port: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut ctxt: xmlNanoFTPCtxtPtr = 0 as *mut xmlNanoFTPCtxt;
    let mut res: std::ffi::c_int = 0;
    xmlNanoFTPInit();
    if server.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if port <= 0 as std::ffi::c_int {
        return 0 as *mut std::ffi::c_void;
    }
    ctxt = xmlNanoFTPNewCtxt(0 as *const std::ffi::c_char) as xmlNanoFTPCtxtPtr;
    if ctxt.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    (*ctxt).hostname = xmlMemStrdup.expect("non-null function pointer")(server);
    if ((*ctxt).hostname).is_null() {
        xmlNanoFTPFreeCtxt(ctxt as *mut std::ffi::c_void);
        return 0 as *mut std::ffi::c_void;
    }
    if port != 0 as std::ffi::c_int {
        (*ctxt).port = port;
    }
    res = xmlNanoFTPConnect(ctxt as *mut std::ffi::c_void);
    if res < 0 as std::ffi::c_int {
        xmlNanoFTPFreeCtxt(ctxt as *mut std::ffi::c_void);
        return 0 as *mut std::ffi::c_void;
    }
    return ctxt as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "1274:1"]
pub unsafe extern "C" fn xmlNanoFTPCwd(
    mut ctx: *mut std::ffi::c_void,
    mut directory: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 400] = [0; 400];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if directory.is_null() {
        return 0 as std::ffi::c_int;
    }
    snprintf(
        buf.as_mut_ptr(),
        ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
        b"CWD %s\r\n\0" as *const u8 as *const std::ffi::c_char,
        directory,
    );
    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return res;
    }
    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
    if res == 4 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if res == 2 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if res == 5 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1323:1"]
pub unsafe extern "C" fn xmlNanoFTPDele(
    mut ctx: *mut std::ffi::c_void,
    mut file: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 400] = [0; 400];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) || file.is_null() {
        return -(1 as std::ffi::c_int);
    }
    snprintf(
        buf.as_mut_ptr(),
        ::core::mem::size_of::<[std::ffi::c_char; 400]>() as size_t,
        b"DELE %s\r\n\0" as *const u8 as *const std::ffi::c_char,
        file,
    );
    buf[(::core::mem::size_of::<[std::ffi::c_char; 400]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return res;
    }
    res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
    if res == 4 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if res == 2 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if res == 5 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1373:1"]
pub unsafe extern "C" fn xmlNanoFTPGetConnection(
    mut ctx: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 200] = [0; 200];
    let mut cur: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut len: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    let mut ad: [std::ffi::c_uchar; 6] = [0; 6];
    let mut adp: *mut std::ffi::c_uchar = 0 as *mut std::ffi::c_uchar;
    let mut portp: *mut std::ffi::c_uchar = 0 as *mut std::ffi::c_uchar;
    let mut temp: [std::ffi::c_uint; 6] = [0; 6];
    let mut dataAddr: sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut dataAddrLen: socklen_t = 0;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut dataAddr as *mut sockaddr_storage as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<sockaddr_storage>() as size_t,
    );
    if (*ctxt).ftpAddr.ss_family as std::ffi::c_int == 10 as std::ffi::c_int {
        (*ctxt).dataFd = socket(
            10 as std::ffi::c_int,
            SOCK_STREAM as std::ffi::c_int,
            IPPROTO_TCP as std::ffi::c_int,
        );
        (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_family =
            10 as sa_family_t;
        dataAddrLen = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
    } else {
        (*ctxt).dataFd = socket(
            2 as std::ffi::c_int,
            SOCK_STREAM as std::ffi::c_int,
            IPPROTO_TCP as std::ffi::c_int,
        );
        (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_family =
            2 as sa_family_t;
        dataAddrLen = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
    }
    if (*ctxt).dataFd == -(1 as std::ffi::c_int) {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"socket failed\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).passive != 0 {
        if (*ctxt).ftpAddr.ss_family as std::ffi::c_int == 10 as std::ffi::c_int {
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
                b"EPSV\r\n\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
                b"PASV\r\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
        res = send(
            (*ctxt).controlFd,
            buf.as_mut_ptr() as *const std::ffi::c_void,
            len as size_t,
            0 as std::ffi::c_int,
        ) as std::ffi::c_int;
        if res < 0 as std::ffi::c_int {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"send failed\0" as *const u8 as *const std::ffi::c_char,
            );
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        res = xmlNanoFTPReadResponse(ctx);
        if res != 2 as std::ffi::c_int {
            if res == 5 as std::ffi::c_int {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return -(1 as std::ffi::c_int);
            } else {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                (*ctxt).passive = 0 as std::ffi::c_int;
            }
        }
        cur = &mut *((*ctxt).controlBuf)
            .as_mut_ptr()
            .offset((*ctxt).controlBufAnswer as isize) as *mut std::ffi::c_char;
        while ((*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32)
            && *cur as std::ffi::c_int != '\0' as i32
        {
            cur = cur.offset(1);
            cur;
        }
        if (*ctxt).ftpAddr.ss_family as std::ffi::c_int == 10 as std::ffi::c_int {
            if sscanf(
                cur,
                b"%u\0" as *const u8 as *const std::ffi::c_char,
                &mut *temp.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
            ) != 1 as std::ffi::c_int
            {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    XML_FTP_EPSV_ANSWER as std::ffi::c_int,
                    b"Invalid answer to EPSV\n\0" as *const u8 as *const std::ffi::c_char,
                );
                if (*ctxt).dataFd != -(1 as std::ffi::c_int) {
                    close((*ctxt).dataFd);
                    (*ctxt).dataFd = -(1 as std::ffi::c_int);
                }
                return -(1 as std::ffi::c_int);
            }
            memcpy(
                &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_addr
                    as *mut in6_addr as *mut std::ffi::c_void,
                &mut (*(&mut (*ctxt).ftpAddr as *mut sockaddr_storage as *mut sockaddr_in6))
                    .sin6_addr as *mut in6_addr as *const std::ffi::c_void,
                ::core::mem::size_of::<in6_addr>() as size_t,
            );
            (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_port =
                __bswap_16(temp[0 as std::ffi::c_int as usize] as __uint16_t) as in_port_t;
        } else {
            if sscanf(
                cur,
                b"%u,%u,%u,%u,%u,%u\0" as *const u8 as *const std::ffi::c_char,
                &mut *temp.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
                &mut *temp.as_mut_ptr().offset(1 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
                &mut *temp.as_mut_ptr().offset(2 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
                &mut *temp.as_mut_ptr().offset(3 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
                &mut *temp.as_mut_ptr().offset(4 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
                &mut *temp.as_mut_ptr().offset(5 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uint,
            ) != 6 as std::ffi::c_int
            {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    XML_FTP_PASV_ANSWER as std::ffi::c_int,
                    b"Invalid answer to PASV\n\0" as *const u8 as *const std::ffi::c_char,
                );
                if (*ctxt).dataFd != -(1 as std::ffi::c_int) {
                    close((*ctxt).dataFd);
                    (*ctxt).dataFd = -(1 as std::ffi::c_int);
                }
                return -(1 as std::ffi::c_int);
            }
            i = 0 as std::ffi::c_int;
            while i < 6 as std::ffi::c_int {
                ad[i as usize] = (temp[i as usize] & 0xff as std::ffi::c_uint) as std::ffi::c_uchar;
                i += 1;
                i;
            }
            memcpy(
                &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_addr
                    as *mut in_addr as *mut std::ffi::c_void,
                &mut *ad.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uchar as *const std::ffi::c_void,
                4 as size_t,
            );
            memcpy(
                &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_port
                    as *mut in_port_t as *mut std::ffi::c_void,
                &mut *ad.as_mut_ptr().offset(4 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_uchar as *const std::ffi::c_void,
                2 as size_t,
            );
        }
        if connect(
            (*ctxt).dataFd,
            &mut dataAddr as *mut sockaddr_storage as *mut sockaddr,
            dataAddrLen,
        ) < 0 as std::ffi::c_int
        {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"Failed to create a data connection\0" as *const u8 as *const std::ffi::c_char,
            );
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
    } else {
        getsockname(
            (*ctxt).dataFd,
            &mut dataAddr as *mut sockaddr_storage as *mut sockaddr,
            &mut dataAddrLen,
        );
        if (*ctxt).ftpAddr.ss_family as std::ffi::c_int == 10 as std::ffi::c_int {
            (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_port =
                0 as in_port_t;
        } else {
            (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_port =
                0 as in_port_t;
        }
        if bind(
            (*ctxt).dataFd,
            &mut dataAddr as *mut sockaddr_storage as *mut sockaddr,
            dataAddrLen,
        ) < 0 as std::ffi::c_int
        {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"bind failed\0" as *const u8 as *const std::ffi::c_char,
            );
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        getsockname(
            (*ctxt).dataFd,
            &mut dataAddr as *mut sockaddr_storage as *mut sockaddr,
            &mut dataAddrLen,
        );
        if listen((*ctxt).dataFd, 1 as std::ffi::c_int) < 0 as std::ffi::c_int {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"listen failed\0" as *const u8 as *const std::ffi::c_char,
            );
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        if (*ctxt).ftpAddr.ss_family as std::ffi::c_int == 10 as std::ffi::c_int {
            let mut buf6: [std::ffi::c_char; 46] = [0; 46];
            inet_ntop(
                10 as std::ffi::c_int,
                &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_addr
                    as *mut in6_addr as *const std::ffi::c_void,
                buf6.as_mut_ptr(),
                46 as socklen_t,
            );
            adp = buf6.as_mut_ptr() as *mut std::ffi::c_uchar;
            portp = &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in6)).sin6_port
                as *mut in_port_t as *mut std::ffi::c_uchar;
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
                b"EPRT |2|%s|%s|\r\n\0" as *const u8 as *const std::ffi::c_char,
                adp,
                portp,
            );
        } else {
            adp = &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_addr
                as *mut in_addr as *mut std::ffi::c_uchar;
            portp = &mut (*(&mut dataAddr as *mut sockaddr_storage as *mut sockaddr_in)).sin_port
                as *mut in_port_t as *mut std::ffi::c_uchar;
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 200]>() as size_t,
                b"PORT %d,%d,%d,%d,%d,%d\r\n\0" as *const u8 as *const std::ffi::c_char,
                *adp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
                *adp.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
                *adp.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
                *adp.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
                *portp.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
                *portp.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xff as std::ffi::c_int,
            );
        }
        buf[(::core::mem::size_of::<[std::ffi::c_char; 200]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
        len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
        res = send(
            (*ctxt).controlFd,
            buf.as_mut_ptr() as *const std::ffi::c_void,
            len as size_t,
            0 as std::ffi::c_int,
        ) as std::ffi::c_int;
        if res < 0 as std::ffi::c_int {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"send failed\0" as *const u8 as *const std::ffi::c_char,
            );
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
        if res != 2 as std::ffi::c_int {
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
    }
    return (*ctxt).dataFd;
}
#[no_mangle]
#[c2rust::src_loc = "1546:1"]
pub unsafe extern "C" fn xmlNanoFTPCloseConnection(
    mut ctx: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut res: std::ffi::c_int = 0;
    let mut rfd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut efd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if ctxt.is_null() || (*ctxt).controlFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    close((*ctxt).dataFd);
    (*ctxt).dataFd = -(1 as std::ffi::c_int);
    tv.tv_sec = 15 as __time_t;
    tv.tv_usec = 0 as __suseconds_t;
    let mut __i: std::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = &mut rfd;
    __i = 0 as std::ffi::c_uint;
    while (__i as std::ffi::c_ulong)
        < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
    {
        (*__arr).__fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
        __i;
    }
    rfd.__fds_bits[((*ctxt).controlFd
        / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as usize] |= ((1 as std::ffi::c_ulong)
        << (*ctxt).controlFd
            % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as __fd_mask;
    let mut __i_0: std::ffi::c_uint = 0;
    let mut __arr_0: *mut fd_set = &mut efd;
    __i_0 = 0 as std::ffi::c_uint;
    while (__i_0 as std::ffi::c_ulong)
        < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
    {
        (*__arr_0).__fds_bits[__i_0 as usize] = 0 as __fd_mask;
        __i_0 = __i_0.wrapping_add(1);
        __i_0;
    }
    efd.__fds_bits[((*ctxt).controlFd
        / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as usize] |= ((1 as std::ffi::c_ulong)
        << (*ctxt).controlFd
            % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
        as __fd_mask;
    res = select(
        (*ctxt).controlFd + 1 as std::ffi::c_int,
        &mut rfd,
        0 as *mut fd_set,
        &mut efd,
        &mut tv,
    );
    if res < 0 as std::ffi::c_int {
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    if res == 0 as std::ffi::c_int {
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
    } else {
        res = xmlNanoFTPGetResponse(ctxt as *mut std::ffi::c_void);
        if res != 2 as std::ffi::c_int {
            close((*ctxt).controlFd);
            (*ctxt).controlFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1597:1"]
unsafe extern "C" fn xmlNanoFTPParseList(
    mut list: *const std::ffi::c_char,
    mut callback: ftpListCallback,
    mut userData: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = list;
    let mut filename: [std::ffi::c_char; 151] = [0; 151];
    let mut attrib: [std::ffi::c_char; 11] = [0; 11];
    let mut owner: [std::ffi::c_char; 11] = [0; 11];
    let mut group: [std::ffi::c_char; 11] = [0; 11];
    let mut month: [std::ffi::c_char; 4] = [0; 4];
    let mut year: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut minute: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut hour: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut day: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut links: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if strncmp(
        cur,
        b"total\0" as *const u8 as *const std::ffi::c_char,
        5 as size_t,
    ) == 0
    {
        cur = cur.offset(5 as std::ffi::c_int as isize);
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            let fresh0 = cur;
            cur = cur.offset(1);
            links = links * 10 as std::ffi::c_int + (*fresh0 as std::ffi::c_int - '0' as i32);
        }
        while *cur as std::ffi::c_int == ' ' as i32
            || *cur as std::ffi::c_int == '\n' as i32
            || *cur as std::ffi::c_int == '\r' as i32
        {
            cur = cur.offset(1);
            cur;
        }
        return cur.offset_from(list) as std::ffi::c_long as std::ffi::c_int;
    } else if *list as std::ffi::c_int == '+' as i32 {
        return 0 as std::ffi::c_int;
    } else {
        while *cur as std::ffi::c_int == ' ' as i32
            || *cur as std::ffi::c_int == '\n' as i32
            || *cur as std::ffi::c_int == '\r' as i32
        {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != ' ' as i32 {
            if i < 10 as std::ffi::c_int {
                let fresh1 = i;
                i = i + 1;
                attrib[fresh1 as usize] = *cur;
            }
            cur = cur.offset(1);
            cur;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
        }
        attrib[10 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            let fresh2 = cur;
            cur = cur.offset(1);
            links = links * 10 as std::ffi::c_int + (*fresh2 as std::ffi::c_int - '0' as i32);
        }
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != ' ' as i32 {
            if i < 10 as std::ffi::c_int {
                let fresh3 = i;
                i = i + 1;
                owner[fresh3 as usize] = *cur;
            }
            cur = cur.offset(1);
            cur;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
        }
        owner[i as usize] = 0 as std::ffi::c_char;
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != ' ' as i32 {
            if i < 10 as std::ffi::c_int {
                let fresh4 = i;
                i = i + 1;
                group[fresh4 as usize] = *cur;
            }
            cur = cur.offset(1);
            cur;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
        }
        group[i as usize] = 0 as std::ffi::c_char;
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            let fresh5 = cur;
            cur = cur.offset(1);
            size = size
                .wrapping_mul(10 as std::ffi::c_ulong)
                .wrapping_add((*fresh5 as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong);
        }
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != ' ' as i32 {
            if i < 3 as std::ffi::c_int {
                let fresh6 = i;
                i = i + 1;
                month[fresh6 as usize] = *cur;
            }
            cur = cur.offset(1);
            cur;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
        }
        month[i as usize] = 0 as std::ffi::c_char;
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            let fresh7 = cur;
            cur = cur.offset(1);
            day = day * 10 as std::ffi::c_int + (*fresh7 as std::ffi::c_int - '0' as i32);
        }
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        if *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
        {
            return 0 as std::ffi::c_int;
        }
        if *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32
            || *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32
        {
            while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
                let fresh8 = cur;
                cur = cur.offset(1);
                hour = hour * 10 as std::ffi::c_int + (*fresh8 as std::ffi::c_int - '0' as i32);
            }
            if *cur as std::ffi::c_int == ':' as i32 {
                cur = cur.offset(1);
                cur;
            }
            while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
                let fresh9 = cur;
                cur = cur.offset(1);
                minute = minute * 10 as std::ffi::c_int + (*fresh9 as std::ffi::c_int - '0' as i32);
            }
        } else {
            while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
                let fresh10 = cur;
                cur = cur.offset(1);
                year = year * 10 as std::ffi::c_int + (*fresh10 as std::ffi::c_int - '0' as i32);
            }
        }
        while *cur as std::ffi::c_int == ' ' as i32 {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != '\n' as i32 && *cur as std::ffi::c_int != '\r' as i32 {
            if i < 150 as std::ffi::c_int {
                let fresh11 = i;
                i = i + 1;
                filename[fresh11 as usize] = *cur;
            }
            cur = cur.offset(1);
            cur;
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
        }
        filename[i as usize] = 0 as std::ffi::c_char;
        if *cur as std::ffi::c_int != '\n' as i32 && *cur as std::ffi::c_int != '\r' as i32 {
            return 0 as std::ffi::c_int;
        }
        while *cur as std::ffi::c_int == '\n' as i32 || *cur as std::ffi::c_int == '\r' as i32 {
            cur = cur.offset(1);
            cur;
        }
    }
    if callback.is_some() {
        callback.expect("non-null function pointer")(
            userData,
            filename.as_mut_ptr(),
            attrib.as_mut_ptr(),
            owner.as_mut_ptr(),
            group.as_mut_ptr(),
            size,
            links,
            year,
            month.as_mut_ptr(),
            day,
            hour,
            minute,
        );
    }
    return cur.offset_from(list) as std::ffi::c_long as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1725:1"]
pub unsafe extern "C" fn xmlNanoFTPList(
    mut ctx: *mut std::ffi::c_void,
    mut callback: ftpListCallback,
    mut userData: *mut std::ffi::c_void,
    mut filename: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 4097] = [0; 4097];
    let mut len: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    let mut indx: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut base: std::ffi::c_int = 0;
    let mut rfd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut efd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null() {
        if xmlNanoFTPCwd(ctxt as *mut std::ffi::c_void, (*ctxt).path) < 1 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        (*ctxt).dataFd = xmlNanoFTPGetConnection(ctxt as *mut std::ffi::c_void);
        if (*ctxt).dataFd == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 4097]>() as size_t,
            b"LIST -L\r\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        if *filename.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '/' as i32 {
            if xmlNanoFTPCwd(ctxt as *mut std::ffi::c_void, (*ctxt).path) < 1 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
        }
        (*ctxt).dataFd = xmlNanoFTPGetConnection(ctxt as *mut std::ffi::c_void);
        if (*ctxt).dataFd == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 4097]>() as size_t,
            b"LIST -L %s\r\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    }
    buf[(::core::mem::size_of::<[std::ffi::c_char; 4097]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return res;
    }
    res = xmlNanoFTPReadResponse(ctxt as *mut std::ffi::c_void);
    if res != 1 as std::ffi::c_int {
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return -res;
    }
    loop {
        tv.tv_sec = 1 as __time_t;
        tv.tv_usec = 0 as __suseconds_t;
        let mut __i: std::ffi::c_uint = 0;
        let mut __arr: *mut fd_set = &mut rfd;
        __i = 0 as std::ffi::c_uint;
        while (__i as std::ffi::c_ulong)
            < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
                .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
        {
            (*__arr).__fds_bits[__i as usize] = 0 as __fd_mask;
            __i = __i.wrapping_add(1);
            __i;
        }
        rfd.__fds_bits[((*ctxt).dataFd
            / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as usize] |= ((1 as std::ffi::c_ulong)
            << (*ctxt).dataFd
                % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as __fd_mask;
        let mut __i_0: std::ffi::c_uint = 0;
        let mut __arr_0: *mut fd_set = &mut efd;
        __i_0 = 0 as std::ffi::c_uint;
        while (__i_0 as std::ffi::c_ulong)
            < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
                .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
        {
            (*__arr_0).__fds_bits[__i_0 as usize] = 0 as __fd_mask;
            __i_0 = __i_0.wrapping_add(1);
            __i_0;
        }
        efd.__fds_bits[((*ctxt).dataFd
            / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as usize] |= ((1 as std::ffi::c_ulong)
            << (*ctxt).dataFd
                % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as __fd_mask;
        res = select(
            (*ctxt).dataFd + 1 as std::ffi::c_int,
            &mut rfd,
            0 as *mut fd_set,
            &mut efd,
            &mut tv,
        );
        if res < 0 as std::ffi::c_int {
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        if res == 0 as std::ffi::c_int {
            res = xmlNanoFTPCheckResponse(ctxt as *mut std::ffi::c_void);
            if res < 0 as std::ffi::c_int {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return -(1 as std::ffi::c_int);
            }
            if res == 2 as std::ffi::c_int {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
        } else {
            len = recv(
                (*ctxt).dataFd,
                &mut *buf.as_mut_ptr().offset(indx as isize) as *mut std::ffi::c_char
                    as *mut std::ffi::c_void,
                (::core::mem::size_of::<[std::ffi::c_char; 4097]>() as size_t)
                    .wrapping_sub((indx + 1 as std::ffi::c_int) as size_t),
                0 as std::ffi::c_int,
            ) as std::ffi::c_int;
            if len < 0 as std::ffi::c_int {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    0 as std::ffi::c_int,
                    b"recv\0" as *const u8 as *const std::ffi::c_char,
                );
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return -(1 as std::ffi::c_int);
            }
            indx += len;
            buf[indx as usize] = 0 as std::ffi::c_char;
            base = 0 as std::ffi::c_int;
            loop {
                res = xmlNanoFTPParseList(
                    &mut *buf.as_mut_ptr().offset(base as isize),
                    callback,
                    userData,
                );
                base += res;
                if !(res > 0 as std::ffi::c_int) {
                    break;
                }
            }
            memmove(
                &mut *buf.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                    as *mut std::ffi::c_char as *mut std::ffi::c_void,
                &mut *buf.as_mut_ptr().offset(base as isize) as *mut std::ffi::c_char
                    as *const std::ffi::c_void,
                (indx - base) as size_t,
            );
            indx -= base;
        }
        if !(len != 0 as std::ffi::c_int) {
            break;
        }
    }
    xmlNanoFTPCloseConnection(ctxt as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1835:1"]
pub unsafe extern "C" fn xmlNanoFTPGetSocket(
    mut ctx: *mut std::ffi::c_void,
    mut filename: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 300] = [0; 300];
    let mut res: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if ctx.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null() && ((*ctxt).path).is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).dataFd = xmlNanoFTPGetConnection(ctxt as *mut std::ffi::c_void);
    if (*ctxt).dataFd == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    snprintf(
        buf.as_mut_ptr(),
        ::core::mem::size_of::<[std::ffi::c_char; 300]>() as size_t,
        b"TYPE I\r\n\0" as *const u8 as *const std::ffi::c_char,
    );
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    res = xmlNanoFTPReadResponse(ctxt as *mut std::ffi::c_void);
    if res != 2 as std::ffi::c_int {
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null() {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 300]>() as size_t,
            b"RETR %s\r\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).path,
        );
    } else {
        snprintf(
            buf.as_mut_ptr(),
            ::core::mem::size_of::<[std::ffi::c_char; 300]>() as size_t,
            b"RETR %s\r\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    }
    buf[(::core::mem::size_of::<[std::ffi::c_char; 300]>() as std::ffi::c_ulong)
        .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as std::ffi::c_char;
    len = strlen(buf.as_mut_ptr()) as std::ffi::c_int;
    res = send(
        (*ctxt).controlFd,
        buf.as_mut_ptr() as *const std::ffi::c_void,
        len as size_t,
        0 as std::ffi::c_int,
    ) as std::ffi::c_int;
    if res < 0 as std::ffi::c_int {
        __xmlIOErr(
            XML_FROM_FTP as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"send failed\0" as *const u8 as *const std::ffi::c_char,
        );
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    res = xmlNanoFTPReadResponse(ctxt as *mut std::ffi::c_void);
    if res != 1 as std::ffi::c_int {
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    return (*ctxt).dataFd;
}
#[no_mangle]
#[c2rust::src_loc = "1900:1"]
pub unsafe extern "C" fn xmlNanoFTPGet(
    mut ctx: *mut std::ffi::c_void,
    mut callback: ftpDataCallback,
    mut userData: *mut std::ffi::c_void,
    mut filename: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    let mut buf: [std::ffi::c_char; 4096] = [0; 4096];
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    let mut rfd: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null() && ((*ctxt).path).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if callback.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if xmlNanoFTPGetSocket(ctxt as *mut std::ffi::c_void, filename) == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    loop {
        tv.tv_sec = 1 as __time_t;
        tv.tv_usec = 0 as __suseconds_t;
        let mut __i: std::ffi::c_uint = 0;
        let mut __arr: *mut fd_set = &mut rfd;
        __i = 0 as std::ffi::c_uint;
        while (__i as std::ffi::c_ulong)
            < (::core::mem::size_of::<fd_set>() as std::ffi::c_ulong)
                .wrapping_div(::core::mem::size_of::<__fd_mask>() as std::ffi::c_ulong)
        {
            (*__arr).__fds_bits[__i as usize] = 0 as __fd_mask;
            __i = __i.wrapping_add(1);
            __i;
        }
        rfd.__fds_bits[((*ctxt).dataFd
            / (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as usize] |= ((1 as std::ffi::c_ulong)
            << (*ctxt).dataFd
                % (8 as std::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as std::ffi::c_int))
            as __fd_mask;
        res = select(
            (*ctxt).dataFd + 1 as std::ffi::c_int,
            &mut rfd,
            0 as *mut fd_set,
            0 as *mut fd_set,
            &mut tv,
        );
        if res < 0 as std::ffi::c_int {
            close((*ctxt).dataFd);
            (*ctxt).dataFd = -(1 as std::ffi::c_int);
            return -(1 as std::ffi::c_int);
        }
        if res == 0 as std::ffi::c_int {
            res = xmlNanoFTPCheckResponse(ctxt as *mut std::ffi::c_void);
            if res < 0 as std::ffi::c_int {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return -(1 as std::ffi::c_int);
            }
            if res == 2 as std::ffi::c_int {
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
        } else {
            len = recv(
                (*ctxt).dataFd,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                ::core::mem::size_of::<[std::ffi::c_char; 4096]>() as size_t,
                0 as std::ffi::c_int,
            ) as std::ffi::c_int;
            if len < 0 as std::ffi::c_int {
                __xmlIOErr(
                    XML_FROM_FTP as std::ffi::c_int,
                    0 as std::ffi::c_int,
                    b"recv failed\0" as *const u8 as *const std::ffi::c_char,
                );
                callback.expect("non-null function pointer")(userData, buf.as_mut_ptr(), len);
                close((*ctxt).dataFd);
                (*ctxt).dataFd = -(1 as std::ffi::c_int);
                return -(1 as std::ffi::c_int);
            }
            callback.expect("non-null function pointer")(userData, buf.as_mut_ptr(), len);
        }
        if !(len != 0 as std::ffi::c_int) {
            break;
        }
    }
    return xmlNanoFTPCloseConnection(ctxt as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1968:1"]
pub unsafe extern "C" fn xmlNanoFTPRead(
    mut ctx: *mut std::ffi::c_void,
    mut dest: *mut std::ffi::c_void,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    if ctx.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).dataFd == -(1 as std::ffi::c_int) {
        return 0 as std::ffi::c_int;
    }
    if dest.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if len <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    len = recv((*ctxt).dataFd, dest, len as size_t, 0 as std::ffi::c_int) as std::ffi::c_int;
    if len <= 0 as std::ffi::c_int {
        if len < 0 as std::ffi::c_int {
            __xmlIOErr(
                XML_FROM_FTP as std::ffi::c_int,
                0 as std::ffi::c_int,
                b"recv failed\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlNanoFTPCloseConnection(ctxt as *mut std::ffi::c_void);
    }
    return len;
}
#[no_mangle]
#[c2rust::src_loc = "1998:1"]
pub unsafe extern "C" fn xmlNanoFTPOpen(mut URL: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    let mut ctxt: xmlNanoFTPCtxtPtr = 0 as *mut xmlNanoFTPCtxt;
    let mut sock: std::ffi::c_int = 0;
    xmlNanoFTPInit();
    if URL.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if strncmp(
        b"ftp://\0" as *const u8 as *const std::ffi::c_char,
        URL,
        6 as size_t,
    ) != 0
    {
        return 0 as *mut std::ffi::c_void;
    }
    ctxt = xmlNanoFTPNewCtxt(URL) as xmlNanoFTPCtxtPtr;
    if ctxt.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if xmlNanoFTPConnect(ctxt as *mut std::ffi::c_void) < 0 as std::ffi::c_int {
        xmlNanoFTPFreeCtxt(ctxt as *mut std::ffi::c_void);
        return 0 as *mut std::ffi::c_void;
    }
    sock = xmlNanoFTPGetSocket(ctxt as *mut std::ffi::c_void, (*ctxt).path);
    if sock == -(1 as std::ffi::c_int) {
        xmlNanoFTPFreeCtxt(ctxt as *mut std::ffi::c_void);
        return 0 as *mut std::ffi::c_void;
    }
    return ctxt as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "2030:1"]
pub unsafe extern "C" fn xmlNanoFTPClose(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlNanoFTPCtxtPtr = ctx as xmlNanoFTPCtxtPtr;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).dataFd != -(1 as std::ffi::c_int) {
        close((*ctxt).dataFd);
        (*ctxt).dataFd = -(1 as std::ffi::c_int);
    }
    if (*ctxt).controlFd != -(1 as std::ffi::c_int) {
        xmlNanoFTPQuit(ctxt as *mut std::ffi::c_void);
        close((*ctxt).controlFd);
        (*ctxt).controlFd = -(1 as std::ffi::c_int);
    }
    xmlNanoFTPFreeCtxt(ctxt as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
