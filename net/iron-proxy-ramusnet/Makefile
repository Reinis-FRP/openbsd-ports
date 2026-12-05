COMMENT =		RamusNet workspace session service for iron-proxy
MODGO_MODNAME =		github.com/Reinis-FRP/iron-proxy-ramusnet
MODGO_VERSION =		v0.1.0
DISTNAME =		iron-proxy-ramusnet-${MODGO_VERSION}
REVISION =		4
CATEGORIES =		net
HOMEPAGE =		https://github.com/Reinis-FRP/iron-proxy-ramusnet

# Private application
PERMIT_PACKAGE =	local use only
WANTLIB =		c pthread

MODULES =		lang/go
WRKDIST =		${WRKSRC}
MAKE_ENV +=		CGO_ENABLED=0 GOTELEMETRY=off
RUN_DEPENDS =		net/iron-proxy lang/python/3
TEST_DEPENDS =		${RUN_DEPENDS}
TEST_TARGET =		./...

post-extract:
	cp ${PORTSDIR}/infrastructure/db/user.list ${WRKDIR}/user.list
	printf '%s\n' '991 _ramusnet _ramusnet net/iron-proxy-ramusnet' \
	    '992  _ramusread net/iron-proxy-ramusnet' >> ${WRKDIR}/user.list

do-install:
	${INSTALL_PROGRAM_DIR} ${PREFIX}/sbin
	${INSTALL_PROGRAM} ${MODGO_WORKSPACE}/bin/iron-proxy-ramusnet \
	    ${PREFIX}/sbin/ramusnet-session
	${INSTALL_DATA_DIR} ${PREFIX}/share/iron-proxy-ramusnet
	${INSTALL_DATA} ${WRKSRC}/workspaces.py ${PREFIX}/share/iron-proxy-ramusnet/

.include "modules.inc"

.include <bsd.port.mk>

PKG_ARGS- +=		-u ${WRKDIR}/user.list
