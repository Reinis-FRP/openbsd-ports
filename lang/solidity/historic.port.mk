BUILD_DEPENDS =		devel/boost
FILESDIR =		${.CURDIR}/../files
CONFIGURE_ARGS +=	-DCMAKE_POLICY_VERSION_MINIMUM=3.5 \
			-DUSE_Z3=OFF -DUSE_CVC4=OFF \
			-DPORT_JSONCPP=${WRKDIR}/jsoncpp

.if !empty(V:M0.5.1[5-7]) || defined(SOLC_COMMIT)
SITES.json =		https://github.com/open-source-parsers/jsoncpp/archive/
DISTFILES.json =	jsoncpp-1.9.2.tar.gz{1.9.2.tar.gz}
EXTRACT_ONLY =		${DISTNAME}${EXTRACT_SUFX}
.endif

PATCHDIR =		${.CURDIR}/../patches
PATCH_LIST =		patch-cmake_EthDependencies_cmake \
			patch-solc_CommandLineInterface_cpp
.if !empty(V:M0.7.*) || !empty(V:M0.6.1[0-2]) || ${V} == "0.6.9"
PATCH_LIST +=		patch-libsolidity_codegen_ir_Common_h
.endif

.if defined(DISTFILES.json)
JSON_ARCHIVE =		${FULLDISTDIR}/jsoncpp-1.9.2.tar.gz
.else
JSON_ARCHIVE =		${WRKSRC}/deps/downloads/jsoncpp-*.tar.gz
.endif

post-extract:
	${TAR} -xzf ${JSON_ARCHIVE} -C ${WRKDIR} -s ',^[^/]*,jsoncpp,'

post-patch:
	sed -i -e '/add_compile_options(-Werror)/d' \
	    -e 's/[\$$]<[\$$]<COMPILE_LANGUAGE:CXX>:-Wextra-semi>/-Wextra-semi/' \
	    ${WRKSRC}/cmake/EthCompilerSettings.cmake

pre-configure:
.if defined(SOLC_COMMIT)
	printf '%s\n' ${SOLC_COMMIT} > ${WRKSRC}/commit_hash.txt
	touch ${WRKSRC}/prerelease.txt
.endif
	cp ${FILESDIR}/jsoncpp.cmake ${WRKSRC}/cmake/jsoncpp.cmake
