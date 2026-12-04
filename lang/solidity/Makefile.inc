ONLY_FOR_ARCHS =	${LE_ARCHS}

COMMENT =		Solidity compiler for the Ethereum Virtual Machine

DISTNAME =		solidity_${V}
PKGNAME =		solc${V}-${V}
CATEGORIES =		lang

HOMEPAGE =		https://soliditylang.org/

# GPLv3+
PERMIT_PACKAGE =	Yes

SITES =			https://github.com/argotorg/solidity/releases/download/v${V}/

COMPILER =		base-clang ports-gcc
MODULES =		devel/cmake

BUILD_DEPENDS =		devel/boost

CONFIGURE_ARGS =	-DCCACHE=OFF -DSOLC_LINK_STATIC=ON -DTESTS=OFF

ALL_TARGET =		solc
PKGDIR =		${.CURDIR}/../pkg
SUBST_VARS =		V

.if ${V:E} < 38
PATCHDIR =		${.CURDIR}/../patches
PATCH_LIST =		patch-libsolidity_codegen_ir_Common_h
.endif

.if ${V:E} <= 30
.include "${.CURDIR}/../legacy.port.mk"
.endif

do-test:
	readelf -l -d ${WRKBUILD}/solc/solc > ${WRKBUILD}/solc.readelf
	! grep -E 'INTERP|\(NEEDED\)' ${WRKBUILD}/solc.readelf
	${WRKBUILD}/solc/solc --version | grep -F 'Version: ${V}+commit.'
	printf '%s\n' '// SPDX-License-Identifier: MIT' \
	    'pragma solidity ${V}; contract C {}' | \
	    ${WRKBUILD}/solc/solc --bin - | grep -q '^60'

do-install:
	${INSTALL_PROGRAM} ${WRKBUILD}/solc/solc ${PREFIX}/bin/solc-${V}
