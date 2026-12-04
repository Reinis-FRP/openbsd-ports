ONLY_FOR_ARCHS =	${LE_ARCHS}

COMMENT =		Solidity compiler for the Ethereum Virtual Machine

V =			0.8.39
DISTNAME =		solidity_${V}
PKGNAME =		solc${V}-${V}
CATEGORIES =		lang

HOMEPAGE =		https://soliditylang.org/

# GPLv3+
PERMIT_PACKAGE =	Yes

WANTLIB =		${COMPILER_LIBCXX} boost_atomic-mt boost_container-mt \
			boost_filesystem-mt boost_program_options-mt c m

SITES =			https://github.com/argotorg/solidity/releases/download/v${V}/

MODULES =		devel/cmake
COMPILER =		base-clang ports-gcc
LIB_DEPENDS =		devel/boost
CONFIGURE_ARGS =	-DBoost_USE_STATIC_LIBS=OFF -DCCACHE=OFF -DTESTS=OFF

ALL_TARGET =		solc
SUBST_VARS =		V

do-test:
	${WRKBUILD}/solc/solc --version | grep -F 'Version: ${V}+commit.'
	printf '%s\n' '// SPDX-License-Identifier: MIT' \
	    'pragma solidity ${V}; contract C {}' | \
	    ${WRKBUILD}/solc/solc --bin - | grep -q '^60'

do-install:
	${INSTALL_PROGRAM} ${WRKBUILD}/solc/solc ${PREFIX}/bin/solc-${V}

.include <bsd.port.mk>
