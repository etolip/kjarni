import unittest

from _support import TempDir
import os
from pathlib import Path
import subprocess
import sys
import time

from kjarni import CancelToken, Indexer, Searcher, SearchMode, KjarniException, SyncStats


class IndexAndSearchTest(unittest.TestCase):
    def test_index_add_and_search(self):
        with TempDir() as docs:
            (docs / "cats.txt").write_text("Cats are small carnivorous mammals that purr and chase mice.")
            (docs / "rust.md").write_text("Rust is a systems programming language focused on memory safety.")
            (docs / "bread.txt").write_text("Sourdough bread is leavened with a starter of wild yeast.")
            (docs / "skip.log").write_text("This file has an extension that is not indexed.")
            index = str(docs / "index")

            indexer = Indexer(extensions=["txt", "md"], quiet=True)
            stats = indexer.create(index, [str(docs)])
            self.assertEqual(stats.documents_indexed, 3)
            self.assertEqual(stats.dimension, 384)

            with self.assertRaises(KjarniException):
                indexer.create(index, [str(docs)])
            indexer.create(index, [str(docs)], force=True)

            (docs / "tea.txt").write_text("Green tea is brewed from unoxidised leaves of the tea plant.")
            self.assertGreaterEqual(indexer.add(index, [str(docs / "tea.txt")]), 1)

            searcher = Searcher(quiet=True)
            self.assertFalse(searcher.has_reranker)

            hits = searcher.search(index, "feline pets")
            self.assertTrue(hits)
            self.assertIn("cats", hits[0].text.lower())
            self.assertIn("cats.txt", str(hits[0].metadata))

            semantic = searcher.search(index, "a drink made from leaves", mode=SearchMode.SEMANTIC, top_k=1)
            self.assertEqual(len(semantic), 1)
            self.assertIn("tea", semantic[0].text.lower())

            keyword = searcher.search(index, "sourdough", mode=SearchMode.KEYWORD)
            self.assertTrue(keyword)
            self.assertIn("sourdough", keyword[0].text.lower())

            filtered = searcher.search(index, "programming", source_pattern="*.md")
            self.assertTrue(filtered)
            for r in filtered:
                self.assertIn("rust.md", str(r.metadata))

            either = searcher.search(index, "programming", filter={"sources": ["cats.txt", "tea.txt"]})
            self.assertTrue(either)
            for r in either:
                self.assertNotIn("rust.md", str(r.metadata))
            self.assertFalse(searcher.search(index, "cats", filter={"must": {"chunk_index": 99}}))
            with self.assertRaises(KjarniException):
                searcher.search(index, "cats", filter={"sourcs": ["cats.txt"]})

            with self.assertRaises(KjarniException):
                searcher.search(str(docs / "nope"), "x")

            self.assertEqual(Indexer.remove(index, [str(docs / "bread.txt")]), 1)
            self.assertFalse(searcher.search(index, "sourdough", mode=SearchMode.KEYWORD))
            self.assertTrue(searcher.search(index, "purr", mode=SearchMode.KEYWORD))
            self.assertEqual(Indexer.remove(index, [str(docs / "bread.txt")]), 0)
            with self.assertRaises(KjarniException):
                Indexer.remove(str(docs / "nope"), [str(docs / "cats.txt")])


    def test_sync_embeds_only_new_and_changed_files_and_drops_deleted_ones(self):
        with TempDir() as docs, TempDir() as home:
            (docs / "cats.txt").write_text("Cats are small carnivorous mammals that purr and chase mice.")
            (docs / "rust.md").write_text("Rust is a systems programming language focused on memory safety.")
            (docs / "bread.txt").write_text("Sourdough bread is leavened with a starter of wild yeast.")
            index = str(home / "index")
            indexer = Indexer(extensions=["txt", "md"], quiet=True)

            self.assertEqual(indexer.sync(index, [str(docs)]), SyncStats(3, 0, 0, 0, 3))
            self.assertEqual(indexer.sync(index, [str(docs)]), SyncStats(0, 0, 0, 3, 0))

            cats = docs / "cats.txt"
            cats.write_text("Cats sleep most of the day.")
            later = time.time() + 60
            os.utime(cats, (later, later))
            (docs / "bread.txt").unlink()
            progress = []
            self.assertEqual(indexer.sync(index, [str(docs)], on_progress=progress.append), SyncStats(0, 1, 1, 1, 1))
            self.assertTrue(progress)

            searcher = Searcher(quiet=True)
            self.assertFalse(searcher.search(index, "sourdough", mode=SearchMode.KEYWORD))
            hits = searcher.search(index, "cats", mode=SearchMode.KEYWORD)
            self.assertEqual([h.text for h in hits], ["Cats sleep most of the day."])
            self.assertEqual(Indexer.info(index).document_count, 2)

    def test_a_cancel_token_alone_works_without_a_progress_callback(self):
        with TempDir() as docs, TempDir() as home:
            (docs / "cats.txt").write_text("Cats are small carnivorous mammals that purr and chase mice.")
            index = str(home / "index")
            indexer = Indexer(quiet=True)
            token = CancelToken()
            self.assertEqual(indexer.create(index, [str(docs)], cancel_token=token).files_processed, 1)
            self.assertEqual(indexer.add(index, [str(docs)], cancel_token=token), 1)
            self.assertEqual(indexer.sync(index, [str(docs)], cancel_token=token).files_unchanged, 1)

    def test_indexing_with_default_settings_writes_nothing_to_stderr(self):
        # Ensure minilm-l6-v2 is cached before measuring default-settings stderr.
        Indexer(model="minilm-l6-v2", quiet=True)

        python_dir = str(Path(__file__).resolve().parents[1])
        script = (
            "import sys; "
            "from kjarni import Indexer; "
            "Indexer(model='minilm-l6-v2').create(sys.argv[1], [sys.argv[2]], force=True)"
        )
        env = os.environ.copy()
        env.pop("RUST_LOG", None)
        env["PYTHONPATH"] = (
            python_dir
            if not env.get("PYTHONPATH")
            else python_dir + os.pathsep + env["PYTHONPATH"]
        )

        with TempDir() as docs, TempDir() as home:
            (docs / "a.txt").write_text("Reykjavik is the capital of Iceland.")
            index = str(home / "my_index")
            proc = subprocess.run(
                [sys.executable, "-c", script, index, str(docs)],
                capture_output=True,
                text=True,
                env=env,
                check=True,
            )
            self.assertEqual(proc.stderr, "")

if __name__ == "__main__":
    unittest.main()
