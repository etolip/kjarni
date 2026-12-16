"""Tests for check_api_compat.py: every rule on small headers and Go files,
and the real header parsed in full.

    cd scripts && python3 -m unittest test_check_api_compat -v
"""

import re
import unittest

import check_api_compat as c

HEADER = """
/* generated */
#ifndef H
#define H
typedef enum KjarniDevice {
  /** cpu */
  KJARNI_DEVICE_CPU = 0,
  KJARNI_DEVICE_GPU = 1,
} KjarniDevice;
typedef struct KjarniChat KjarniChat;
typedef struct KjarniConfig {
  /** device */
  enum KjarniDevice device;
  const char *model_path;
} KjarniConfig;
typedef bool (*KjarniStreamFn)(const char *text, void *user_data);
#ifdef __cplusplus
extern "C" {
#endif
enum KjarniDevice kjarni_device(void);
struct KjarniChat *kjarni_chat_new(const struct KjarniConfig *config,
                                   KjarniStreamFn callback);
#ifdef __cplusplus
}
#endif
#endif
"""

GO = """package kjarni

type Chat struct{ h uintptr }
type options struct{}

func NewChat(model string) (*Chat, error) {
func (c *Chat) Send(text string) (string, error) {
func (c *Chat) close() {
func helper() {
"""


def c_breaks(new, old=HEADER):
    return c.compare_c(c.parse_c(old), c.parse_c(new))


def go_breaks(new, old=GO):
    return c.compare_go(c.parse_go([old]), c.parse_go([new]))


class ParseC(unittest.TestCase):
    def test_reads_every_kind_of_declaration(self):
        api = c.parse_c(HEADER)
        self.assertEqual(api["enums"], {"KjarniDevice": {"KJARNI_DEVICE_CPU": 0, "KJARNI_DEVICE_GPU": 1}})
        self.assertEqual(api["structs"], {"KjarniConfig": ["enum KjarniDevice device", "const char *model_path"]})
        self.assertEqual(api["callbacks"], {"KjarniStreamFn": "bool (const char *text, void *user_data)"})
        self.assertEqual(
            api["functions"],
            {
                "kjarni_device": "enum KjarniDevice (void)",
                "kjarni_chat_new": "struct KjarniChat * (const struct KjarniConfig *config, KjarniStreamFn callback)",
            },
        )

    def test_reads_every_declaration_of_the_real_header(self):
        text = (c.ROOT / c.HEADER).read_text()
        api = c.parse_c(text)
        # Every line that starts a function or callback declaration.
        starts = len(re.findall(r"^[A-Za-z][^\n]*\(", c.strip_c(text), flags=re.M))
        self.assertEqual(len(api["functions"]) + len(api["callbacks"]), starts)
        typedefs = len(re.findall(r"^typedef (enum|struct) \w+ \{", text, flags=re.M))
        self.assertEqual(len(api["enums"]) + len(api["structs"]), typedefs)

    def test_an_unreadable_header_is_an_error_not_a_pass(self):
        with self.assertRaises(ValueError):
            c.parse_c("/* nothing here */")


class CompareC(unittest.TestCase):
    def test_the_same_header_passes(self):
        self.assertEqual(c_breaks(HEADER), ([], []))

    def test_additions_pass(self):
        new = HEADER.replace("KJARNI_DEVICE_GPU = 1,", "KJARNI_DEVICE_GPU = 1,\n  KJARNI_DEVICE_NPU = 2,")
        new = new.replace("enum KjarniDevice kjarni_device(void);", "enum KjarniDevice kjarni_device(void);\nvoid kjarni_new(void);")
        new = new.replace("#endif\n#endif", "#endif\ntypedef struct KjarniOther {\n  int a;\n} KjarniOther;\n#endif")
        self.assertEqual(c_breaks(new), ([], []))

    def test_a_field_at_the_end_passes_with_a_note(self):
        new = HEADER.replace("const char *model_path;", "const char *model_path;\n  int32_t threads;")
        breaks, notes = c_breaks(new)
        self.assertEqual(breaks, [])
        self.assertEqual(len(notes), 1)
        self.assertIn("int32_t threads", notes[0])
        self.assertIn("recompiled", notes[0])

    def test_a_field_in_what_was_padding_passes_with_a_note(self):
        # `device` is 4 bytes and `model_path` 8: there are 4 bytes between.
        new = HEADER.replace("enum KjarniDevice device;", "enum KjarniDevice device;\n  bool verbose;")
        breaks, notes = c_breaks(new)
        self.assertEqual(breaks, [])
        self.assertEqual(len(notes), 1)
        self.assertIn("padding (bool verbose)", notes[0])

    def test_a_field_that_moves_another_or_is_unknown_breaks(self):
        for field in ["int64_t big;", "int32_t a;\n  int32_t b;", "SomeType x;", "char name[4];"]:
            new = HEADER.replace("enum KjarniDevice device;", "enum KjarniDevice device;\n  " + field)
            (b,), _ = c_breaks(new)
            self.assertIn("fields removed, renamed, retyped or reordered", b, field)

    def test_the_live_word_of_the_real_header_has_its_flag_and_speaker_in_padding(self):
        api = c.parse_c((c.ROOT / c.HEADER).read_text())
        self.assertEqual(c.layout(api["structs"]["KjarniLiveWord"], api), ([0, 4, 5, 8], 16, 8))

    def test_a_removed_function_breaks(self):
        (b,), _ = c_breaks(HEADER.replace("enum KjarniDevice kjarni_device(void);", ""))
        self.assertEqual(b, "C function kjarni_device was removed")

    def test_a_changed_signature_breaks(self):
        (b,), _ = c_breaks(HEADER.replace("KjarniStreamFn callback);", "KjarniStreamFn callback, int x);"))
        self.assertIn("C function kjarni_chat_new changed", b)

    def test_a_changed_callback_breaks(self):
        (b,), _ = c_breaks(HEADER.replace("void *user_data);", "void *data, int n);"))
        self.assertIn("C callback KjarniStreamFn changed", b)

    def test_a_renumbered_or_removed_enum_value_breaks(self):
        (b,), _ = c_breaks(HEADER.replace("KJARNI_DEVICE_GPU = 1", "KJARNI_DEVICE_GPU = 2"))
        self.assertEqual(b, "C enum value KjarniDevice::KJARNI_DEVICE_GPU changed from 1 to 2")
        (b,), _ = c_breaks(HEADER.replace("  KJARNI_DEVICE_GPU = 1,\n", ""))
        self.assertEqual(b, "C enum value KjarniDevice::KJARNI_DEVICE_GPU was removed")

    def test_a_reordered_renamed_retyped_or_removed_field_breaks(self):
        for new in [
            HEADER.replace(
                "  enum KjarniDevice device;\n  const char *model_path;",
                "  const char *model_path;\n  enum KjarniDevice device;",
            ),
            HEADER.replace("model_path;", "path;"),
            HEADER.replace("const char *model_path;", "char *model_path;"),
            HEADER.replace("  const char *model_path;\n", ""),
        ]:
            (b,), _ = c_breaks(new)
            self.assertIn("C struct KjarniConfig: fields removed, renamed, retyped or reordered", b)

    def test_whitespace_and_comments_do_not_matter(self):
        new = HEADER.replace("const char *model_path;", "/** path */\n  const char*   model_path ;")
        self.assertEqual(c_breaks(new), ([], []))


class CompareGo(unittest.TestCase):
    def test_reads_exported_names_only(self):
        api = c.parse_go([GO])
        self.assertEqual(api["funcs"], {"NewChat": "(model string) (*Chat, error)", "Chat.Send": "(text string) (string, error)"})
        self.assertEqual(api["types"], {"Chat"})

    def test_additions_and_unexported_changes_pass(self):
        new = GO + "func NewThing() {\ntype Thing struct{}\n"
        new = new.replace("func helper() {", "").replace("func (c *Chat) close() {", "")
        self.assertEqual(go_breaks(new), [])

    def test_removals_and_signature_changes_break(self):
        self.assertEqual(go_breaks(GO.replace("func NewChat(model string) (*Chat, error) {", "")), ["Go func NewChat was removed"])
        (b,) = go_breaks(GO.replace("Send(text string)", "Send(text string, n int)"))
        self.assertIn("Go func Chat.Send changed", b)
        self.assertIn("Go type Chat was removed", go_breaks(GO.replace("type Chat struct", "type chat struct")))

    def test_reads_the_real_binding(self):
        api = c.parse_go(c.go_files_now())
        self.assertIn("NewChat", api["funcs"])


class Changelog(unittest.TestCase):
    def test_a_breaking_entry_counts_only_under_unreleased(self):
        self.assertTrue(c.changelog_has_breaking("# C\n\n## Unreleased\n\n- **Breaking: x.** y\n\n## 0.9.0\n"))
        self.assertFalse(c.changelog_has_breaking("# C\n\n## Unreleased\n\n- **Faster.** y\n\n## 0.5.0\n\n- **Breaking: x**\n"))


if __name__ == "__main__":
    unittest.main()
