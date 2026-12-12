COMMENT =		command-line client for WhatsApp

MODGO_MODNAME =		github.com/openclaw/wacli
MODGO_VERSION =		v0.28.0
DISTNAME =		wacli-${MODGO_VERSION}
CATEGORIES =		net

HOMEPAGE =		https://wacli.sh/

# MIT
PERMIT_PACKAGE =	Yes

WANTLIB +=		c m pthread sqlite3

MODULES =		lang/go
LIB_DEPENDS =		databases/sqlite3

MAKE_ENV +=		CGO_ENABLED=1 GOTELEMETRY=off \
			CGO_CFLAGS="-I${LOCALBASE}/include" \
			CGO_LDFLAGS="-L${LOCALBASE}/lib"
MODGO_FLAGS +=		-tags=libsqlite3,sqlite_fts5

# A source-inspection test locates client.go through runtime.Caller.
MODGO_TEST_FLAGS =	-trimpath=false
TEST_ENV +=		WACLI_PROOF_CLI=${MODGO_WORKSPACE}/bin/wacli
TEST_TARGET =		./...

.include "modules.inc"

.include <bsd.port.mk>
