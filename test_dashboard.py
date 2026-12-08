import unittest
from dashboard import connect,seed,discover,post
class TestCurio(unittest.TestCase):
    def setUp(self):
        self.db=connect(":memory:")
        seed(self.db)
    def tearDown(self): self.db.close()
    def test_discovery(self):
        self.assertTrue(any(r[1]=="terminal-lab" for r in discover(self.db,"terminal collaboration")))
        self.assertEqual(discover(self.db,"unrelatedzz"),[])
    def test_room(self):
        post(self.db,"curio","builder-demo","hello")
        self.assertEqual(self.db.execute("SELECT body FROM messages ORDER BY id DESC LIMIT 1").fetchone()[0],"hello")
    def test_seed(self):
        seed(self.db)
        self.assertEqual(self.db.execute("SELECT count(*) FROM members").fetchone()[0],3)
if __name__=="__main__": unittest.main()
