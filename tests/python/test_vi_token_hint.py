import pytest

from sea_g2p import G2P, SEAPipeline


@pytest.mark.parametrize("word,vi", [("y", "ˈi"), ("i", "ˈi"), ("in", "ˈin"),
                                    ("e", "ˈɛ"), ("im", "ˈim"), ("u", "ˈu")])
def test_isolated_shared_token_prefers_vietnamese_only_on_request(word, vi):
    pipeline = SEAPipeline()
    assert pipeline.run(word) != vi
    assert pipeline.run(word, prefer_vi=True) == vi
    assert pipeline.run([word], prefer_vi=True) == [vi]
    assert G2P().convert(word, prefer_vi=True) == vi


def test_token_hint_does_not_change_context_or_explicit_english():
    pipeline = SEAPipeline()
    controls = ["email", "marketing", "in the email", "I am here",
                "y tế", "bản in", "E kíp", "<en>in</en>"]
    assert pipeline.run(controls, prefer_vi=True) == pipeline.run(controls)
    assert pipeline.run("in.", prefer_vi=True) == "ˈin."
