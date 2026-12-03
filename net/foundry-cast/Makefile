ONLY_FOR_ARCHS =	amd64

COMMENT =		Ethereum command-line client with Ledger wallet support
PKGNAME =		foundry-cast-1.10.0
REVISION =		1
CATEGORIES =		net
DIST_TUPLE =		github foundry-rs foundry v1.10.0 .
DIST_TUPLE +=		github DaniPopes evm2 \
			e25a95fb27de49d06ae9a23c4c9ee578a81504fc git/evm2-e25a95fb27de49d06ae9a23c4c9ee578a81504fc
DIST_TUPLE +=		github alloy-rs core \
			1e17055e111d087cd303186f9c4eeaee9af11684 git/core-1e17055e111d087cd303186f9c4eeaee9af11684
DIST_TUPLE +=		github category-labs monad-alloy-evm2 \
			95db06bd60922cfc01f712ec66be9327df3d7f33 git/monad-alloy-evm2-95db06bd60922cfc01f712ec66be9327df3d7f33
DIST_TUPLE +=		github foundry-rs base \
			8d20ec38f386e91a56a13ff21020c6b61c3f8823 git/base-8d20ec38f386e91a56a13ff21020c6b61c3f8823
DIST_TUPLE +=		github foundry-rs evm2-networks \
			b90cf83a877af2d9141a282ae493ec54ca50f0c9 git/evm2-networks-b90cf83a877af2d9141a282ae493ec54ca50f0c9
DIST_TUPLE +=		github foundry-rs foundry-core \
			4d183274aed94cccbac20d8871916d7abc1036e2 git/foundry-core-4d183274aed94cccbac20d8871916d7abc1036e2
DIST_TUPLE +=		github foundry-rs foundry-core \
			989f05e23c64b5a96c62ea962191eb1af74a2804 git/foundry-core-989f05e23c64b5a96c62ea962191eb1af74a2804
DIST_TUPLE +=		github foundry-rs optimism \
			502f4baaaf7eb90d1e57919c4f0d3e1a6226df6c git/optimism-502f4baaaf7eb90d1e57919c4f0d3e1a6226df6c
DIST_TUPLE +=		github paradigmxyz reth-core \
			275ce4cf5befeb9f1e8acd935ff2882d2d25fc61 git/reth-core-275ce4cf5befeb9f1e8acd935ff2882d2d25fc61
DIST_TUPLE +=		github paradigmxyz reth \
			f551b680945f55698833666e8d48034b3034bfc9 git/reth-f551b680945f55698833666e8d48034b3034bfc9
DIST_TUPLE +=		github paradigmxyz solar \
			e7a91fc70f29dc8d0c236d56a2aa7706dc2555cf git/solar-e7a91fc70f29dc8d0c236d56a2aa7706dc2555cf
DIST_TUPLE +=		github rust-cli rexpect \
			2ed0b1898d7edaf6a85bedbae71a01cc578958fc git/rexpect-2ed0b1898d7edaf6a85bedbae71a01cc578958fc
DIST_TUPLE +=		github tempoxyz mpp-rs \
			fa51e6ae93197aadc16cb34d2ef97d6259ef9342 git/mpp-rs-fa51e6ae93197aadc16cb34d2ef97d6259ef9342
DIST_TUPLE +=		github tempoxyz tempo \
			9634fed25ed0b19d7d7680c949a1706181a4086f git/tempo-9634fed25ed0b19d7d7680c949a1706181a4086f

# MIT or Apache-2.0
PERMIT_PACKAGE =	Yes

MODULES =		devel/cargo lang/clang
MODCLANG_COMPILER_LINKS = No
CONFIGURE_STYLE =	cargo
BUILD_DEPENDS +=	devel/cmake/core devel/gmake lang/python/3
LIB_DEPENDS =		archivers/zstd databases/sqlite3 devel/libusb1
WANTLIB +=		${MODCARGO_WANTLIB} m sqlite3 usb-1.0 usbhid zstd

MODCARGO_RUSTFLAGS +=	-Lnative=${WRKDIR}
MODCARGO_NO_DEFAULT_FEATURES = Yes
MODCARGO_FEATURES =	cast/optimism
MODCARGO_BUILD_ARGS =	--frozen -p cast --bin cast
MODCARGO_ENV +=		LIBCLANG_PATH=${LOCALBASE}/llvm${MODCLANG_VERSION}/lib \
			LD_LIBRARY_PATH=${LOCALBASE}/llvm${MODCLANG_VERSION}/lib \
			LIBSQLITE3_SYS_USE_PKG_CONFIG=1 \
			TAG_NAME=v1.10.0 \
			VERGEN_GIT_SHA=083e22994195d6a7e3ad3104d0b57f478c9b9062 \
			SOURCE_DATE_EPOCH=1795099705

.include "crates.inc"

LEDGER_CRATE =		${MODCARGO_VENDOR_DIR}/coins-ledger-0.14.1
AGAVE_FILES =		${.CURDIR}/../agave/files

post-patch:
	${INSTALL_DATA} ${FILESDIR}/openbsd.rs ${FILESDIR}/openbsd_test.rs \
	    ${LEDGER_CRATE}/src/transports/native/
	${CC} ${CFLAGS} -c -o ${WRKDIR}/ledger_uhid.o ${AGAVE_FILES}/ledger_uhid.c
	ar rcs ${WRKDIR}/libledger_uhid.a ${WRKDIR}/ledger_uhid.o

post-configure:
	${LOCALBASE}/bin/python3 ${FILESDIR}/git-sources.py ${WRKSRC}

do-install:
	${INSTALL_PROGRAM} ${MODCARGO_TARGET_DIR}/release/cast ${PREFIX}/bin/

do-test:
	# Build only the vendored transport's unit tests, using the Foundry lockfile.
	${MODCARGO_CARGO_RUN} rustc --frozen -p coins-ledger --lib --crate-type bin -- --test
	${MODCARGO_TARGET_DIR}/debug/coins_ledger
	sh ${FILESDIR}/smoke-test ${MODCARGO_TARGET_DIR}/release/cast

.include <bsd.port.mk>
