ONLY_FOR_ARCHS =	amd64

COMMENT-cast =		Ethereum command-line client with Ledger wallet support
COMMENT-anvil =		local Ethereum node for development and testing
COMMENT-forge =		Ethereum smart contract build and test tool
COMMENT-chisel =	interactive Solidity shell

V =			1.10.0
SOLC_V =		0.8.39
MULTI_PACKAGES =	-cast -anvil -forge -chisel
SUBPACKAGE ?=		-cast
REVISION-cast =		6
REVISION-anvil =	2
REVISION-forge =	0
DIST_TUPLE =		github foundry-rs foundry v${V} .

# Cargo.lock pins two revisions of foundry-core. Keep each checkout separate.
.for account project commit in \
	DaniPopes evm2 e25a95fb27de49d06ae9a23c4c9ee578a81504fc \
	alloy-rs core 1e17055e111d087cd303186f9c4eeaee9af11684 \
	category-labs monad-alloy-evm2 95db06bd60922cfc01f712ec66be9327df3d7f33 \
	foundry-rs base 8d20ec38f386e91a56a13ff21020c6b61c3f8823 \
	foundry-rs evm2-networks b90cf83a877af2d9141a282ae493ec54ca50f0c9 \
	foundry-rs foundry-core 4d183274aed94cccbac20d8871916d7abc1036e2 \
	foundry-rs foundry-core 989f05e23c64b5a96c62ea962191eb1af74a2804 \
	foundry-rs optimism 502f4baaaf7eb90d1e57919c4f0d3e1a6226df6c \
	paradigmxyz reth-core 275ce4cf5befeb9f1e8acd935ff2882d2d25fc61 \
	paradigmxyz reth f551b680945f55698833666e8d48034b3034bfc9 \
	paradigmxyz solar e7a91fc70f29dc8d0c236d56a2aa7706dc2555cf \
	rust-cli rexpect 2ed0b1898d7edaf6a85bedbae71a01cc578958fc \
	tempoxyz mpp-rs fa51e6ae93197aadc16cb34d2ef97d6259ef9342 \
	tempoxyz tempo 9634fed25ed0b19d7d7680c949a1706181a4086f
DIST_TUPLE +=		github ${account} ${project} ${commit} \
			git/${project}-${commit}
.endfor

CATEGORIES =		net

# MIT or Apache-2.0
PERMIT_PACKAGE =	Yes

WANTLIB =		${MODCARGO_WANTLIB} m sqlite3 zstd
WANTLIB-cast =		${WANTLIB} usb-1.0 usbhid
WANTLIB-forge =		${WANTLIB-cast}

MODULES =		devel/cargo lang/clang
MODCLANG_COMPILER_LINKS = No

BUILD_DEPENDS +=	devel/cmake/core devel/gmake lang/python/3
LIB_DEPENDS =		archivers/zstd databases/sqlite3
LIB_DEPENDS-cast =	${LIB_DEPENDS} devel/libusb1
LIB_DEPENDS-forge =	${LIB_DEPENDS-cast}
RUN_DEPENDS-chisel =	lang/solidity/${SOLC_V}
TEST_DEPENDS =		lang/solidity/${SOLC_V}

CONFIGURE_STYLE =	cargo

MODCARGO_RUSTFLAGS +=	-Lnative=${WRKDIR}
MODCARGO_NO_DEFAULT_FEATURES = Yes
MODCARGO_FEATURES =	cast/optimism anvil/cli anvil/optimism anvil/js-tracer \
			forge/optimism chisel/optimism
MODCARGO_BUILD_ARGS =	--frozen -p cast --bin cast -p anvil --bin anvil \
			-p forge --bin forge -p chisel --bin chisel
MODCARGO_ENV +=		LIBCLANG_PATH=${LOCALBASE}/llvm${MODCLANG_VERSION}/lib \
			LD_LIBRARY_PATH=${LOCALBASE}/llvm${MODCLANG_VERSION}/lib \
			TAG_NAME=v${V} \
			VERGEN_GIT_SHA=083e22994195d6a7e3ad3104d0b57f478c9b9062 \
			SOURCE_DATE_EPOCH=1795099705

.include "crates.inc"

LEDGER_CRATE =		${MODCARGO_VENDOR_DIR}/coins-ledger-0.14.1
LEDGER_FILES =		${.CURDIR}/../../sysutils/ledger-access/files
TEST_SOLC =		${LOCALBASE}/bin/solc-${SOLC_V}

post-patch:
	${INSTALL_DATA} ${FILESDIR}/openbsd.rs ${FILESDIR}/openbsd_test.rs \
	    ${LEDGER_CRATE}/src/transports/native/

post-configure:
	${LOCALBASE}/bin/python3 ${FILESDIR}/git-sources.py ${WRKSRC}

pre-build:
	${CC} ${CPPFLAGS} ${CFLAGS} -c -o ${WRKDIR}/ledger_uhid.o \
	    ${LEDGER_FILES}/ledger_uhid.c
	${AR} rcs ${WRKDIR}/libledger_uhid.a ${WRKDIR}/ledger_uhid.o

do-install:
	${INSTALL_PROGRAM} ${MODCARGO_TARGET_DIR}/release/{cast,anvil,forge,chisel} \
	    ${PREFIX}/bin/

# Build the transport unit tests against the same lockfile as Cast.
do-test:
	${MODCARGO_CARGO_RUN} rustc --frozen -p coins-ledger --lib \
	    --crate-type bin -- --test
	${MODCARGO_TARGET_DIR}/debug/coins_ledger
	sh ${FILESDIR}/smoke-test ${MODCARGO_TARGET_DIR}/release/cast
	sh ${FILESDIR}/smoke-test-anvil ${MODCARGO_TARGET_DIR}/release/anvil \
	    ${MODCARGO_TARGET_DIR}/release/cast
	sh ${FILESDIR}/smoke-test-forge ${MODCARGO_TARGET_DIR}/release/forge \
	    ${TEST_SOLC}
	sh ${FILESDIR}/smoke-test-chisel ${MODCARGO_TARGET_DIR}/release/chisel \
	    ${TEST_SOLC}

.include <bsd.port.mk>
