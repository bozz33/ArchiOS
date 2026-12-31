import itertools
import unittest

from offer_model import Offers
from selection_gate import SelectionGate


class SelectionGateTests(unittest.TestCase):
    def setUp(self):
        self.offers = Offers()
        self.gate = SelectionGate(self.offers)

    def new_offer(self, source, target, content):
        gen = self.offers.begin(source, target)
        self.offers.publish(gen, content)
        return gen

    def test_hover_cannot_request_content(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        with self.assertRaises(ValueError):
            self.gate.request_payload(':0')

    def test_valid_drop_delivers_matching_content(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        self.assertTrue(self.gate.accept_payload(token, 'sha-a'))

    def test_bad_content_is_refused(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        self.assertFalse(self.gate.accept_payload(token, 'sha-b'))
        self.assertFalse(self.gate.accept_payload(token, 'sha-a'))

    def test_delayed_response_after_replacement_is_refused(self):
        a = self.new_offer('wine-a', 'pcmanfm', 'sha-a')
        b = self.new_offer('wine-b', 'pcmanfm', 'sha-b')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        old = self.gate.request_payload(':0')
        self.gate.activate(':0', b)
        self.assertFalse(self.gate.accept_payload(old, 'sha-a'))
        self.offers.drop(b, 'sha-b')
        fresh = self.gate.request_payload(':0')
        self.assertTrue(self.gate.accept_payload(fresh, 'sha-b'))

    def test_reacquisition_same_offer_invalidates_old_callbacks(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        b = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', b)
        self.assertFalse(self.gate.accept_payload(token, 'sha-a'))

    def test_cancel_invalidates_even_after_request(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        self.offers.cancel(a)
        self.gate.invalidate(':0')
        self.assertFalse(self.gate.accept_payload(token, 'sha-a'))

    def test_duplicate_reply_is_refused(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        self.assertTrue(self.gate.accept_payload(token, 'sha-a'))
        self.assertFalse(self.gate.accept_payload(token, 'sha-a'))

    def test_isolation_between_displays(self):
        a = self.new_offer('wine-a', 'pcmanfm', 'sha-a')
        b = self.new_offer('wine-b', 'xfe', 'sha-b')
        self.gate.activate(':0', a)
        self.gate.activate(':1', b)
        self.offers.drop(a, 'sha-a')
        self.offers.drop(b, 'sha-b')
        ta = self.gate.request_payload(':0')
        tb = self.gate.request_payload(':1')
        self.gate.invalidate(':0')
        self.assertFalse(self.gate.accept_payload(ta, 'sha-a'))
        self.assertTrue(self.gate.accept_payload(tb, 'sha-b'))

    def test_empty_and_unknown_owner_rejected(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        with self.assertRaises(ValueError):
            self.gate.activate('', a)
        with self.assertRaises(ValueError):
            self.gate.request_payload(':0')
        with self.assertRaises(ValueError):
            self.gate.activate(':0', 999)

    def test_cancelled_offer_cannot_activate(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.offers.cancel(a)
        with self.assertRaises(ValueError):
            self.gate.activate(':0', a)

    def test_no_reader_before_drop(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        with self.assertRaises(ValueError):
            self.offers.acquire(a, 'sha-a')

    def test_finished_offer_callback_allowed_until_selection_released(self):
        a = self.new_offer('wine', 'pcmanfm', 'sha-a')
        self.gate.activate(':0', a)
        self.offers.drop(a, 'sha-a')
        token = self.gate.request_payload(':0')
        self.offers.finish(a)
        self.assertTrue(self.gate.accept_payload(token, 'sha-a'))
        self.gate.invalidate(':0')
        with self.assertRaises(ValueError):
            self.gate.request_payload(':0')

    def test_all_callback_orders_after_preemption_refuse_stale(self):
        # Exhaustively reorder three possible late deliveries, with a fresh
        # request interleaved: all six orders must reject the previous owner.
        for order in itertools.permutations(('old-one', 'old-two', 'new')):
            offers = Offers()
            gate = SelectionGate(offers)
            a = offers.begin('wine-a', 'pcmanfm')
            offers.publish(a, 'sha-a')
            gate.activate(':0', a)
            offers.drop(a, 'sha-a')
            old1, old2 = gate.request_payload(':0'), gate.request_payload(':0')
            b = offers.begin('wine-b', 'pcmanfm')
            offers.publish(b, 'sha-b')
            gate.activate(':0', b)
            offers.drop(b, 'sha-b')
            fresh = gate.request_payload(':0')
            tokens = {
                'old-one': (old1, 'sha-a'),
                'old-two': (old2, 'sha-a'),
                'new': (fresh, 'sha-b'),
            }
            for item in order:
                token, data = tokens[item]
                self.assertEqual(gate.accept_payload(token, data), item == 'new')


if __name__ == '__main__':
    unittest.main()
