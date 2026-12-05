# These compilers use interfaces removed from newer versions of Boost.
SITES.boost =		https://archives.boost.io/release/1.74.0/source/
DISTFILES.boost =	boost_1_74_0.tar.bz2
EXTRACT_ONLY =		${DISTFILES}

FILESDIR =		${.CURDIR}/../files
CONFIGURE_ARGS =	-DPORT_VERSION=${V} -DPORT_COMMIT=${SOLC_COMMIT} \
			-DPORT_JSONCPP=${WRKDIR}/jsoncpp \
			-DPORT_BOOST=${WRKDIR}/boost_1_74_0
.if !empty(V:M0.[1-3].*) || !empty(V:M0.4.[0-7])
SITES.json =		https://github.com/open-source-parsers/jsoncpp/archive/
DISTFILES.json =	jsoncpp-1.7.7.tar.gz{1.7.7.tar.gz}
JSON_ARCHIVE =		${FULLDISTDIR}/jsoncpp-1.7.7.tar.gz
.else
JSON_ARCHIVE =		${WRKSRC}/deps/downloads/jsoncpp-*.tar.gz
.endif

.if !empty(V:M0.4.[3-9])
PATCHDIR =		${.CURDIR}/../patches
PATCH_LIST =		patch-libsolidity_analysis_SemVerHandler_h
.endif

.if defined(WEB3CORE)
SITES.core =		https://github.com/ethereum/libweb3core/archive/
DISTFILES.core =	libweb3core-${WEB3CORE}.tar.gz{${WEB3CORE}.tar.gz}
EXTRACT_ONLY +=		libweb3core-${WEB3CORE}.tar.gz
CONFIGURE_ARGS +=	-DPORT_CORE=${WRKDIR}/libweb3core-${WEB3CORE}
.endif
.if defined(ETHEREUM)
SITES.eth =		https://github.com/ethereum/libethereum/archive/
DISTFILES.eth =		libethereum-${ETHEREUM}.tar.gz{${ETHEREUM}.tar.gz}
EXTRACT_ONLY +=		libethereum-${ETHEREUM}.tar.gz
CONFIGURE_ARGS +=	-DPORT_ETH=${WRKDIR}/libethereum-${ETHEREUM}
.endif
.if defined(CORE_MONO)
SITES.core =		https://github.com/ethereum/webthree-umbrella/archive/
DISTFILES.core =	webthree-umbrella-${CORE_MONO}.tar.gz{${CORE_MONO}.tar.gz}
EXTRACT_ONLY +=		webthree-umbrella-${CORE_MONO}.tar.gz
CONFIGURE_ARGS +=	-DPORT_CORE=${WRKDIR}/webthree-umbrella-${CORE_MONO} \
			-DPORT_ETH=${WRKDIR}/webthree-umbrella-${CORE_MONO}
.endif
.if defined(MONOLITH)
CONFIGURE_ARGS +=	-DPORT_CORE=${WRKSRC} -DPORT_ETH=${WRKSRC}
EXTRACT_ONLY =		${DISTNAME}.tar.gz
.endif

post-extract:
	${TAR} -xjf ${FULLDISTDIR}/boost_1_74_0.tar.bz2 \
	    -C ${WRKDIR} boost_1_74_0/boost boost_1_74_0/libs/filesystem/src \
	    boost_1_74_0/libs/program_options/src boost_1_74_0/libs/regex/src \
	    boost_1_74_0/libs/atomic/src boost_1_74_0/libs/thread/src/pthread \
	    boost_1_74_0/libs/random/src
	${TAR} -xzf ${JSON_ARCHIVE} -C ${WRKDIR} -s ',^[^/]*,jsoncpp,'

post-patch:
	sh ${FILESDIR}/prepare-classic ${WRKDIR}/boost_1_74_0 ${WRKSRC} \
	    ${WRKDIR}/libethereum-* ${WRKDIR}/libweb3core-* \
	    ${WRKDIR}/webthree-umbrella-*

pre-configure:
	cp ${FILESDIR}/classic.cmake ${WRKSRC}/CMakeLists.txt
	cp ${FILESDIR}/jsoncpp.cmake ${WRKSRC}/port-jsoncpp.cmake
	cp ${FILESDIR}/classic-BuildInfo.h.in ${WRKSRC}/port-BuildInfo.h.in
