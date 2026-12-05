"""Tests of the API gate scripts: they import the scripts of this folder and the test support of scripts/ci."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for directory in (os.path.dirname(HERE), os.path.join(os.path.dirname(os.path.dirname(HERE)), "ci")):
    if directory not in sys.path:
        sys.path.insert(0, directory)
