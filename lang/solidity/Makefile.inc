ONLY_FOR_ARCHS =	${LE_ARCHS}

COMMENT =		Solidity compiler for the Ethereum Virtual Machine

PKGNAME =		solc${V}-${V}
CATEGORIES =		lang

HOMEPAGE =		https://soliditylang.org/

# GPLv3+
PERMIT_PACKAGE =	Yes

.if defined(MONOLITH)
DISTNAME =		webthree-umbrella-${MONOLITH}
SITES =			https://github.com/ethereum/webthree-umbrella/archive/
DISTFILES =		${DISTNAME}.tar.gz{${MONOLITH}.tar.gz}
.elif defined(SOLC_COMMIT)
GH_ACCOUNT =		argotorg
GH_PROJECT =		solidity
GH_TAGNAME =		v${V}
.else
DISTNAME =		solidity_${V}
SITES =			https://github.com/argotorg/solidity/releases/download/v${V}/
.endif

COMPILER =		base-clang ports-gcc
MODULES =		devel/cmake

CONFIGURE_ARGS =	-DCCACHE=OFF -DSOLC_LINK_STATIC=ON -DTESTS=OFF

ALL_TARGET =		solc
PKGDIR =		${.CURDIR}/../pkg
SUBST_VARS =		V

.if !empty(V:M0.8.*)
BUILD_DEPENDS =		devel/boost
.  if ${V:E} < 38
PATCHDIR =		${.CURDIR}/../patches
PATCH_LIST =		patch-libsolidity_codegen_ir_Common_h
.  endif

.  if ${V:E} <= 30
.include "${.CURDIR}/../legacy.port.mk"
.  endif
.elif !empty(V:M0.[1-4].*) || !empty(V:M0.5.[0-9]) || !empty(V:M0.5.1[0-3])
.include "${.CURDIR}/../classic.port.mk"
.else
.include "${.CURDIR}/../historic.port.mk"
.endif

.if defined(MONOLITH)
TEST_BIN =		--binary stdout
.else
TEST_BIN =		--bin
.endif

do-test:
	readelf -l -d ${WRKBUILD}/solc/solc > ${WRKBUILD}/solc.readelf
	! grep -E 'INTERP|\(NEEDED\)' ${WRKBUILD}/solc.readelf
.if !empty(V:M0.8.*)
	${WRKBUILD}/solc/solc --version | grep -F 'Version: ${V}+commit.'
	printf '%s\n' '// SPDX-License-Identifier: MIT' \
	    'pragma solidity ${V}; contract C {}' | \
	    ${WRKBUILD}/solc/solc --bin - | grep -q '^60'
.else
	${WRKBUILD}/solc/solc --version | grep -E 'Version: ${V:S/./\./g}[+-]'
	printf '%s\n' 'contract C {' \
	    'function f() public returns (uint) { return 42; } }' \
	    > ${WRKBUILD}/smoke.sol
	${WRKBUILD}/solc/solc ${TEST_BIN} ${WRKBUILD}/smoke.sol \
	    > ${WRKBUILD}/smoke.bin
	grep -Eq '^[[:xdigit:]]{12,}$$' ${WRKBUILD}/smoke.bin
.endif

do-install:
	${INSTALL_PROGRAM} ${WRKBUILD}/solc/solc ${PREFIX}/bin/solc-${V}
