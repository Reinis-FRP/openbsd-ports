COMMENT =		hotplug access to Ledger hardware wallets

PKGNAME =		ledger-access-1.0
DISTFILES =
CATEGORIES =		sysutils

# Local overlay sources previously shipped with Agave.
PERMIT_PACKAGE =	Yes

WANTLIB =		c usbhid

# Read the builder's mk.conf before validating the group.
.include <bsd.port.arch.mk>

LEDGER_GROUP ?=		ledgerusb
SUBST_VARS +=		LEDGER_GROUP
.if "${LEDGER_GROUP:Q:C/^[A-Za-z0-9_.][A-Za-z0-9_.-]{0,30}$/1/}" != "1"
ERRORS +=		"LEDGER_GROUP must be a valid OpenBSD group name"
.endif

do-build:
	${CC} ${CPPFLAGS} ${CFLAGS} -DLEDGER_GROUP=\"${LEDGER_GROUP}\" \
	    ${LDFLAGS} -o ${WRKBUILD}/ledger-access ${FILESDIR}/ledger-access.c \
	    ${FILESDIR}/ledger_uhid.c -lusbhid

do-test:
	${WRKBUILD}/ledger-access attach 0 sd0
	${WRKBUILD}/ledger-access rescan 0 uhid-invalid
	! ${WRKBUILD}/ledger-access unknown 0 sd0

do-install:
	${INSTALL_PROGRAM_DIR} ${PREFIX}/libexec/ledger-access
	${INSTALL_PROGRAM} ${WRKBUILD}/ledger-access ${PREFIX}/libexec/ledger-access/
	${SUBST_PROGRAM} ${FILESDIR}/ledger-rescan \
	    ${PREFIX}/libexec/ledger-access/ledger-rescan
	${INSTALL_DATA_DIR} ${PREFIX}/share/examples/ledger-access
	${SUBST_PROGRAM} ${FILESDIR}/ledger-hook \
	    ${PREFIX}/share/examples/ledger-access/ledger-hook

.include <bsd.port.mk>
