# Keep the static compiler independent of optional host solver libraries.
.if ${V:E} <= 28
CONFIGURE_ARGS +=	-DUSE_Z3=OFF
.endif
.if ${V:E} <= 26
CONFIGURE_ARGS +=	-DUSE_CVC4=OFF
.endif
.if ${V:E} <= 25
CONFIGURE_ARGS +=	-DJSONCPP_CMAKE_ARGS=-DCCACHE_EXECUTABLE=OFF
.endif
.if ${V:E} >= 17
CONFIGURE_ARGS +=	-DPEDANTIC=OFF
.endif
.if ${V:E} <= 17
PATCH_LIST +=		patch-solc_CommandLineInterface_cpp
.  if ${V:E} == 17
PATCH_LIST +=		patch-libsolidity_lsp_LanguageServer_cpp
.  endif
.elif ${V:E} < 30
PATCH_LIST +=		patch-libsolidity_interface_SMTSolverCommand_cpp \
			patch-libsolidity_formal_ModelChecker_cpp
.endif
.if ${V:E} <= 13
PATCH_LIST +=		patch-cmake_EthCompilerSettings_cmake
.endif
.if ${V} == "0.8.1" || ${V} == "0.8.2"
PATCH_LIST +=		patch-libsolutil_Algorithms_h
.elif ${V:E} == 7
PATCH_LIST +=		patch-libyul_optimiser_StackToMemoryMover_h
.endif

# These releases normally fetch additional sources from CMake. Fetch the
# same archives with the ports framework and seed the upstream download cache.
.if ${V:E} <= 26
.  if ${V:E} >= 1
EXTRACT_ONLY =		${DISTNAME}${EXTRACT_SUFX}
.    if ${V:E} < 16
RANGE_V =		0.11.0
.    else
RANGE_V =		0.12.0
.    endif
SITES.range =		https://github.com/ericniebler/range-v3/archive/
DISTFILES.range =	range-v3-${RANGE_V}.tar.gz{${RANGE_V}.tar.gz}
SOLC_DOWNLOADS =	range-v3-${RANGE_V}.tar.gz
.  endif

.  if ${V:E} >= 10
.    if ${V:E} < 22
FMT_V =			8.0.1
.    else
FMT_V =			9.1.0
.    endif
SITES.fmt =		https://github.com/fmtlib/fmt/archive/
DISTFILES.fmt =		fmt-${FMT_V}.tar.gz{${FMT_V}.tar.gz}
SOLC_DOWNLOADS +=	fmt-${FMT_V}.tar.gz
.  endif

.  if ${V:E} == 26
SITES.json =	https://github.com/nlohmann/json/releases/download/v3.11.3/
DISTFILES.json =	nlohmann-json-3.11.3.hpp{json.hpp}
.  endif
.endif

pre-configure:
.if defined(SOLC_DOWNLOADS)
	${INSTALL_DATA_DIR} ${WRKSRC}/deps/downloads
	${INSTALL_DATA} ${SOLC_DOWNLOADS:S,^,${FULLDISTDIR}/,} \
	    ${WRKSRC}/deps/downloads/
.endif
.if ${V:E} == 26
	${INSTALL_DATA_DIR} ${WRKSRC}/deps/nlohmann/nlohmann
	${INSTALL_DATA} ${FULLDISTDIR}/nlohmann-json-3.11.3.hpp \
	    ${WRKSRC}/deps/nlohmann/nlohmann/json.hpp
.endif
	# Boost.System is header-only with the version of Boost in ports.
	sed -i -e 's/;system"/"/' ${WRKSRC}/cmake/EthDependencies.cmake
	sed -i -e 's/ Boost::system//g' ${WRKSRC}/libsolutil/CMakeLists.txt \
	    ${WRKSRC}/tools/CMakeLists.txt
.if ${V:E} < 17
	sed -i -e '/add_compile_options(-Werror)/d' \
	    ${WRKSRC}/cmake/EthCompilerSettings.cmake
.endif
