#!/usr/bin/env python3
"""
R0.7: executable, purely in-memory update-policy model.
Not an updater, TUF implementation, bootloader, security boundary or real
signature verifier. The VerifiedEnvelope fields are simulated outputs of a
future independently validated verifier. No disk, network, or device writes.
"""
from dataclasses import dataclass, replace
import hashlib
import unittest


class Refused(ValueError):
    """A transition fails without changing prior immutable state."""


@dataclass(frozen=True)
class Deployment:
    sequence: int
    digest: str
    min_schema: int
    max_schema: int

    def reads(self, schema: int) -> bool:
        return self.min_schema <= schema <= self.max_schema


@dataclass(frozen=True)
class VerifiedEnvelope:
    target: Deployment
    signature_valid: bool
    content_hash_valid: bool
    metadata_fresh: bool
    channel_matches: bool
    metadata_version: int
    bytes_required: int


@dataclass(frozen=True)
class Health:
    boot_id: int
    digest: str
    root_integrity: bool
    persistent_data_readable: bool
    desktop_usable: bool
    wce_smoke: bool


@dataclass(frozen=True)
class State:
    active: Deployment
    rollback: Deployment | None
    pending: Deployment | None = None
    phase: str = "stable"
    metadata_highwater: int = 1
    release_highwater: int = 1
    security_floor: int = 1
    data_schema: int = 1
    trials_remaining: int = 0
    boot_id: int = 0
    quarantined: frozenset[str] = frozenset()

    def safe(self, d: Deployment | None) -> bool:
        return bool(d and d.sequence >= self.security_floor and
                    d.digest not in self.quarantined and d.reads(self.data_schema))


def stage(s: State, e: VerifiedEnvelope, free_bytes: int, attempts: int = 2) -> State:
    if s.phase != "stable" or s.pending is not None:
        raise Refused("busy or recovery required")
    if not isinstance(attempts, int) or not 1 <= attempts <= 3:
        raise Refused("bounded retry budget")
    if not all((e.signature_valid, e.content_hash_valid, e.metadata_fresh, e.channel_matches)):
        raise Refused("external verifier rejected metadata or content")
    if e.metadata_version < s.metadata_highwater or e.target.sequence <= s.release_highwater:
        raise Refused("remote rollback or replay")
    if (e.target.sequence < s.security_floor or e.target.digest in s.quarantined or
            not e.target.reads(s.data_schema) or not s.safe(s.active)):
        raise Refused("unsafe candidate or fallback")
    if e.target.digest in {d.digest for d in (s.active, s.rollback) if d is not None}:
        raise Refused("candidate reuses a retained deployment digest")
    if len(e.target.digest) != 64 or any(c not in "0123456789abcdef" for c in e.target.digest):
        raise Refused("invalid digest syntax")
    if e.bytes_required <= 0 or free_bytes < e.bytes_required:
        raise Refused("insufficient space")
    return replace(s, pending=e.target, phase="staged", trials_remaining=attempts,
                   metadata_highwater=e.metadata_version, release_highwater=e.target.sequence)


def fallback(s: State) -> State:
    if s.pending is None:
        raise Refused("no candidate")
    quarantine = s.quarantined | {s.pending.digest}
    return replace(s, pending=None, trials_remaining=0,
                   phase="stable" if s.safe(s.active) else "recovery",
                   quarantined=quarantine)


def begin_boot(s: State) -> State:
    # Called before boot dispatch. Reboot before a valid blessing consumes a try.
    if s.phase not in ("staged", "trial") or s.pending is None:
        raise Refused("no staged candidate")
    if not s.safe(s.pending) or s.trials_remaining == 0:
        return fallback(s)
    return replace(s, phase="trial", trials_remaining=s.trials_remaining - 1,
                   boot_id=s.boot_id + 1)


def bless(s: State, h: Health) -> State:
    if s.phase != "trial" or s.pending is None:
        raise Refused("candidate not booted")
    if h.boot_id != s.boot_id or h.digest != s.pending.digest:
        raise Refused("stale or mismatched report")
    if not s.safe(s.pending) or not all((h.root_integrity, h.persistent_data_readable,
                                        h.desktop_usable, h.wce_smoke)):
        return fallback(s)
    return replace(s, active=s.pending, rollback=s.active if s.safe(s.active) else None,
                   pending=None, phase="stable", trials_remaining=0)


def local_rollback(s: State) -> State:
    # Explicit locally trusted deployment is different from accepting old remote metadata.
    if s.phase != "stable" or s.pending is not None:
        raise Refused("busy")
    if not s.safe(s.rollback):
        if s.safe(s.active):
            raise Refused("rollback not authorized; keep valid active deployment")
        return replace(s, phase="recovery")
    return replace(s, active=s.rollback, rollback=s.active if s.safe(s.active) else None)


def advance_security_floor(s: State, floor: int) -> State:
    # Trusted revocation decision, simulated: not a user-editable input in production.
    if floor < s.security_floor:
        raise Refused("security floor cannot decrease")
    updated = replace(s, security_floor=floor)
    # Avoid committing a boot which is no longer authorized.
    if updated.pending is not None and not updated.safe(updated.pending):
        return fallback(updated)
    if updated.pending is None and not updated.safe(updated.active):
        return replace(updated, phase="recovery")
    return updated


def migrate_data(s: State, schema: int) -> State:
    # Only backward-readable schema changes during a trial; destructive schema
    # migration is a separate backup/restore qualification, not supported here.
    if (s.phase == "recovery" or schema < s.data_schema or not s.active.reads(schema) or
            (s.pending is not None and not s.pending.reads(schema)) or
            (s.rollback is not None and not s.rollback.reads(schema))):
        raise Refused("migration would break a retained deployment")
    return replace(s, data_schema=schema)


def dep(n, lo=1, hi=2):
    return Deployment(n, hashlib.sha256(f"synthetic-deployment-{n}".encode()).hexdigest(), lo, hi)


def envelope(n=2, **kw):
    return replace(VerifiedEnvelope(dep(n), True, True, True, True, n, 100), **kw)


class Tests(unittest.TestCase):
    def setUp(self):
        self.s = State(active=dep(1), rollback=None)

    def staged(self, **kw):
        return stage(self.s, envelope(**kw), 1000)

    def trial(self):
        return begin_boot(self.staged())

    def health(self, s, **kw):
        return replace(Health(s.boot_id, s.pending.digest, True, True, True, True), **kw)

    def test_stage_does_not_change_active(self):
        t = self.staged()
        self.assertEqual(t.active, self.s.active)
        self.assertEqual(t.phase, "staged")

    def test_invalid_signature(self):
        with self.assertRaises(Refused): self.staged(signature_valid=False)

    def test_wrong_hash(self):
        with self.assertRaises(Refused): self.staged(content_hash_valid=False)

    def test_metadata_expired(self):
        with self.assertRaises(Refused): self.staged(metadata_fresh=False)

    def test_wrong_channel(self):
        with self.assertRaises(Refused): self.staged(channel_matches=False)

    def test_remote_rollback(self):
        with self.assertRaises(Refused): stage(self.s, envelope(1), 1000)

    def test_metadata_rollback(self):
        with self.assertRaises(Refused): self.staged(metadata_version=0)

    def test_invalid_digest(self):
        with self.assertRaises(Refused): self.staged(target=replace(dep(2), digest="bad"))

    def test_disk_full(self):
        with self.assertRaises(Refused): stage(self.s, envelope(), 99)

    def test_concurrent_update(self):
        with self.assertRaises(Refused): stage(self.staged(), envelope(3), 1000)

    def test_candidate_schema(self):
        with self.assertRaises(Refused): self.staged(target=dep(2, 2, 3))

    def test_retry_budget(self):
        with self.assertRaises(Refused): stage(self.s, envelope(), 1000, attempts=4)

    def test_boot_consumes_try(self):
        self.assertEqual(self.trial().trials_remaining, 1)

    def test_interrupted_boots_exhaust_budget(self):
        t = self.trial()
        t = begin_boot(t)
        self.assertEqual(t.trials_remaining, 0)
        u = begin_boot(t)
        self.assertEqual(u.active, self.s.active)
        self.assertIn(dep(2).digest, u.quarantined)
        self.assertEqual(u.phase, "stable")

    def test_stale_bless_rejected(self):
        t = begin_boot(self.trial())
        with self.assertRaises(Refused): bless(t, self.health(t, boot_id=t.boot_id-1))

    def test_mismatched_digest_rejected(self):
        t = self.trial()
        with self.assertRaises(Refused): bless(t, self.health(t, digest=dep(3).digest))

    def test_no_bless_before_trial(self):
        t = self.staged()
        with self.assertRaises(Refused): bless(t, self.health(t))

    def test_every_health_gate_required(self):
        for gate in ("root_integrity", "persistent_data_readable", "desktop_usable", "wce_smoke"):
            with self.subTest(gate=gate):
                t = self.trial()
                u = bless(t, self.health(t, **{gate: False}))
                self.assertEqual(u.active, self.s.active)
                self.assertIn(t.pending.digest, u.quarantined)

    def test_bless_retains_rollback(self):
        t = self.trial()
        u = bless(t, self.health(t))
        self.assertEqual(u.active, dep(2))
        self.assertEqual(u.rollback, dep(1))

    def test_local_rollback_keeps_highwater(self):
        t = self.trial()
        u = local_rollback(bless(t,self.health(t)))
        self.assertEqual(u.active, dep(1))
        self.assertEqual(u.release_highwater, 2)
        with self.assertRaises(Refused): stage(u, envelope(2), 1000)

    def test_security_floor_forbids_revoked_rollback(self):
        t = self.trial()
        u = advance_security_floor(bless(t, self.health(t)), 2)
        with self.assertRaises(Refused): local_rollback(u)
        self.assertEqual(u.active, dep(2))
        self.assertEqual(u.phase, "stable")
        with self.assertRaises(Refused): advance_security_floor(u, 1)

    def test_revoked_both_requires_recovery(self):
        u = advance_security_floor(self.staged(), 3)
        self.assertEqual(u.phase, "recovery")
        self.assertIsNone(u.pending)

    def test_rollback_schema_preserved(self):
        t = self.staged(target=dep(2, 1, 3))
        with self.assertRaises(Refused): migrate_data(t, 3)
        self.assertEqual(migrate_data(t, 2).data_schema, 2)

    def test_failed_digest_quarantined(self):
        t = self.trial()
        u = bless(t, self.health(t, wce_smoke=False))
        spoof = replace(dep(3), digest=dep(2).digest)
        with self.assertRaises(Refused): stage(u, envelope(3, target=spoof), 1000)

    def test_reused_retained_digest_refused(self):
        with self.assertRaises(Refused): self.staged(target=replace(dep(2), digest=dep(1).digest))

    def test_no_rollback_keeps_valid_current(self):
        with self.assertRaises(Refused): local_rollback(self.s)
        self.assertEqual(self.s.phase, "stable")

    def test_bad_transition_preserves_prior_state(self):
        before = self.s
        with self.assertRaises(Refused): self.staged(content_hash_valid=False)
        self.assertEqual(self.s, before)
        self.assertIsNone(self.s.pending)


if __name__ == "__main__":
    unittest.main(verbosity=2)
