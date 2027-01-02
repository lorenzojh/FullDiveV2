import logging
from logging.handlers import RotatingFileHandler
from pathlib import Path

ROOT = Path(__file__).resolve().parent
LOG = ROOT / "logs" / "fulldive.log"

LOG.parent.mkdir(exist_ok=True)

logger = logging.getLogger("FullDive")
logger.setLevel(logging.DEBUG)

if not logger.handlers:
    handler = RotatingFileHandler(
        LOG,
        maxBytes=5_000_000,
        backupCount=3,
        delay=True
    )

    handler.setFormatter(logging.Formatter(
        "%(asctime)s | %(levelname)s | %(message)s"
    ))

    logger.addHandler(handler)

def event(event_name, **details):
    logger.info("%s | %s", event_name, details)

def failure(name):
    logger.exception(name)

from collections import deque
import json, os
_feed=deque(maxlen=4)
_feedpath=ROOT/'activity.json'
def activity(message):
    _feed.append(str(message).replace('\n',' ')[:180])
    temp=_feedpath.with_suffix('.tmp')
    temp.write_text(json.dumps(list(_feed)))
    os.replace(temp,_feedpath)
_log_event=event
def event(event_name, **details):
    _log_event(event_name, **details)
    if event_name=='SPEECH_TRANSCRIBED':
        _feed.clear(); activity('Heard: '+str(details.get('text','')))
    elif event_name in ('REGEX_MATCH','SEMANTIC_ACTION'):
        activity(('Regex: ' if event_name=='REGEX_MATCH' else 'MiniLM: ')+str(details.get('action','')))
    elif event_name in ('EXTENDED_BROWSER_ACTION','BROWSER_ACTION'):
        activity('Executing: '+str(details.get('action','')))
    elif event_name=='EXTENDED_BROWSER_SUCCESS':
        activity('Completed in '+str(details.get('seconds',''))+' s')
    elif event_name=='TERMINAL_COMMAND_DISPATCHED': activity('Terminal launched; output not yet verified')
    elif event_name=='SEMANTIC_MODEL_LOADED': activity('Local semantic model loaded')
