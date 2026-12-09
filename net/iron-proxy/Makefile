ONLY_FOR_ARCHS =	amd64

COMMENT =		egress proxy with domain policy and credential injection

V =			0.61.0
REVISION =		1
MODGO_MODNAME =		github.com/ironsh/iron-proxy
MODGO_VERSION =		v${V}
DISTNAME =		iron-proxy-${MODGO_VERSION}
CATEGORIES =		net
HOMEPAGE =		https://github.com/paradigmxyz/iron-proxy

# Apache-2.0
PERMIT_PACKAGE =	Yes

# Go records unversioned DT_NEEDED entries for both base libraries.
WANTLIB =		c pthread

MODULES =		lang/go
MODGO_BUILDDEP =	No
MODGO_WORKSPACE =	${WRKDIR}/gopath
MODGO_LDFLAGS +=	-X ${MODGO_MODNAME}/internal/version.Version=${V}
MAKE_ENV +=		CGO_ENABLED=0 GOTELEMETRY=off
TEST_TARGET =		./cmd/... ./internal/... \
			github.com/1password/onepassword-sdk-go/internal

# OpenBSD 8.0 ships Go 1.27.1. Upstream requires the TLS fixes in 1.27.3.
GO_TOOLCHAIN =		go1.27.3.openbsd-amd64.tar.gz
SITES.toolchain =	https://dl.google.com/go/
DISTFILES.toolchain =	${GO_TOOLCHAIN}
EXTRACT_ONLY +=		${GO_TOOLCHAIN}

# Extract the pinned 1Password SDK for the OpenBSD build-tag patches.
OP_SDK =		github.com/ironsh/onepassword-sdk-go
OP_VERSION =		v0.0.0-20260430210150-17395b1aedb5
EXTRACT_ONLY +=		${MODGO_DIST_SUBDIR}/${OP_SDK}/@v/${OP_VERSION}.zip
WRKDIST =		${WRKSRC}

post-extract:
	cp ${PORTSDIR}/infrastructure/db/user.list ${WRKDIR}/user.list
	echo "990 _ironproxy _ironproxy net/iron-proxy" >> ${WRKDIR}/user.list
	ln -s ${WRKDIR}/go/bin/go ${WRKDIR}/bin/go
	mv ${WRKDIR}/${OP_SDK}@${OP_VERSION} ${WRKSRC}/onepassword-sdk-go

post-install:
	${INSTALL_DATA_DIR} ${PREFIX}/share/examples/iron-proxy
	${SUBST_DATA} ${FILESDIR}/proxy.yaml \
	    ${PREFIX}/share/examples/iron-proxy/proxy.yaml
	${SUBST_DATA} ${FILESDIR}/services.toml \
	    ${PREFIX}/share/examples/iron-proxy/services.toml

.include "modules.inc"

.include <bsd.port.mk>

# Validate the private service account together with the stock ports accounts.
PKG_ARGS- +=		-u ${WRKDIR}/user.list
