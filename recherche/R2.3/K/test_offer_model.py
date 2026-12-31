import unittest
from offer_model import Offers, Phase


class OfferModelTests(unittest.TestCase):
    def setUp(self):
        self.m = Offers()

    def test_concurrent_offers_have_distinct_generations(self):
        a = self.m.begin('7zip-a', 'pcmanfm')
        b = self.m.begin('7zip-b', 'xfe')
        self.assertNotEqual(a, b)
        self.m.publish(a, 'sha-alpha')
        self.m.publish(b, 'sha-beta')
        self.m.drop(b, 'sha-beta')
        self.m.cancel(a)
        self.assertEqual(self.m.snapshot(b).phase, Phase.DROPPED)

    def test_old_content_cannot_be_used_by_next_offer(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.publish(a, 'sha-alpha')
        self.m.cancel(a)
        b = self.m.begin('7zip', 'pcmanfm')
        with self.assertRaises(ValueError):
            self.m.drop(b, 'sha-alpha')
        self.m.publish(b, 'sha-beta')
        with self.assertRaises(ValueError):
            self.m.drop(b, 'sha-alpha')
        self.m.drop(b, 'sha-beta')

    def test_cancelled_cannot_drop_or_publish_again(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.cancel(a)
        for fn in (lambda: self.m.publish(a, 'sha'), lambda: self.m.drop(a, 'sha')):
            with self.assertRaises(ValueError):
                fn()

    def test_finished_is_not_reader_release(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.publish(a, 'sha')
        self.m.drop(a, 'sha')
        self.m.acquire(a, 'sha')
        self.m.finish(a)
        with self.assertRaises(ValueError):
            self.m.reclaim(a, source_dead=True, target_released=True)
        self.m.release_reader(a)
        self.m.reclaim(a, source_dead=True, target_released=True)

    def test_reclaim_requires_evidence_of_quiescence(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.cancel(a)
        for source_dead, target_released in ((False, True), (True, False), (False, False)):
            with self.assertRaises(ValueError):
                self.m.reclaim(a, source_dead=source_dead, target_released=target_released)
        self.m.reclaim(a, source_dead=True, target_released=True)

    def test_reclaim_rejected_for_active_offer(self):
        a = self.m.begin('7zip', 'pcmanfm')
        with self.assertRaises(ValueError):
            self.m.reclaim(a, source_dead=True, target_released=True)

    def test_unknown_and_reclaimed_offers_rejected(self):
        with self.assertRaises(ValueError):
            self.m.cancel(123)
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.cancel(a)
        self.m.reclaim(a, source_dead=True, target_released=True)
        with self.assertRaises(ValueError):
            self.m.publish(a, 'sha')

    def test_no_double_finish(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.publish(a, 'sha')
        self.m.drop(a, 'sha')
        self.m.finish(a)
        with self.assertRaises(ValueError):
            self.m.finish(a)

    def test_no_duplicate_publication(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.publish(a, 'sha-one')
        with self.assertRaises(ValueError):
            self.m.publish(a, 'sha-two')

    def test_acquire_requires_matching_content(self):
        a = self.m.begin('7zip', 'pcmanfm')
        self.m.publish(a, 'sha-one')
        self.m.drop(a, 'sha-one')
        with self.assertRaises(ValueError):
            self.m.acquire(a, 'sha-two')

    def test_unbalanced_release_rejected(self):
        a = self.m.begin('7zip', 'pcmanfm')
        with self.assertRaises(ValueError):
            self.m.release_reader(a)

    def test_snapshot_does_not_mutate_internal_state(self):
        a = self.m.begin('7zip', 'pcmanfm')
        snap = self.m.snapshot(a)
        snap.phase = Phase.CANCELLED
        self.assertEqual(self.m.snapshot(a).phase, Phase.OFFERED)


if __name__ == '__main__':
    unittest.main()
