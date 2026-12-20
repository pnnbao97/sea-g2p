"""G2P must open the dictionary the caller names."""
import pytest

from sea_g2p import G2P


def test_custom_db_path_is_used(tmp_path):
    with pytest.raises(Exception):
        G2P(db_path=str(tmp_path / "missing.bin"))


def test_default_dictionary():
    assert G2P().convert("xin chào") == G2P(db_path=None).convert("xin chào")
