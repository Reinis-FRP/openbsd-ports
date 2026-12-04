ONLY_FOR_ARCHS =	${LE_ARCHS}

COMMENT =		Solidity compiler for the Ethereum Virtual Machine

V =			0.8.39
DISTNAME =		solidity_${V}
PKGNAME =		solc${V}-${V}
REVISION =		0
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
SUBST_VARS =		V

do-test:
	readelf -l -d ${WRKBUILD}/solc/solc > ${WRKBUILD}/solc.readelf
	! grep -E 'INTERP|\(NEEDED\)' ${WRKBUILD}/solc.readelf
	${WRKBUILD}/solc/solc --version | grep -F 'Version: ${V}+commit.'
	printf '%s\n' '// SPDX-License-Identifier: MIT' \
	    'pragma solidity ${V}; contract C {}' | \
	    ${WRKBUILD}/solc/solc --bin - | grep -q '^60'

do-install:
	${INSTALL_PROGRAM} ${WRKBUILD}/solc/solc ${PREFIX}/bin/solc-${V}

.include <bsd.port.mk>
