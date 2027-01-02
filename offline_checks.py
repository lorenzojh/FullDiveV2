"""Shared unittest setup. Keep simulated actions out of live logs and overlay."""
import unittest
from unittest.mock import patch
import diagnostics

def setUpModule():
    for target in (patch.object(diagnostics.logger, 'disabled', True),
                   patch.object(diagnostics, 'activity', return_value=None)):
        target.start()
        unittest.addModuleCleanup(target.stop)
