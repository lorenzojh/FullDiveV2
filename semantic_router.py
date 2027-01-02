import re
import time
import numpy as np
import onnxruntime as ort

from pathlib import Path
from tokenizers import Tokenizer
from diagnostics import event

ROOT = Path(__file__).resolve().parent
MODEL = ROOT / "models/minilm"

session = None
tokenizer = None
reference_vectors = None

EXAMPLES = {
    "new_tab": [
        "Open a new tab",
        "Give me another tab",
        "Create another browser tab",
        "Start a fresh tab",
        "I need a blank tab"
    ],
    "open_browser": [
        "Open Chrome",
        "Launch Google Chrome",
        "Bring up the browser",
        "Start my web browser"
    ],
    "close_tab": [
        "Close this tab",
        "Get rid of this tab",
        "Remove the current browser tab",
        "I am done with this tab"
    ],
    "next_tab": [
        "Switch to the next tab",
        "Move one tab to the right",
        "Show me the following tab"
    ],
    "previous_tab": [
        "Switch to the previous tab",
        "Move one tab to the left",
        "Show me the preceding tab"
    ],
    "back": [
        "Go back a page",
        "Return to the previous webpage",
        "Take me back to the last page"
    ],
    "forward": [
        "Go forward a page",
        "Move forward in browser history"
    ],
    "reload": [
        "Refresh this page",
        "Reload the website",
        "Load this page again",
        "Update the current webpage"
    ],
    "scroll_down": [
        "Scroll down",
        "Move further down the page",
        "Show me what is below",
        "Let me see further down"
    ],
    "scroll_up": [
        "Scroll up",
        "Move higher on the page",
        "Show me what is above"
    ],
    "zoom_in": [
        "Zoom in",
        "Make the webpage bigger",
        "Increase the page size"
    ],
    "zoom_out": [
        "Zoom out",
        "Make the webpage smaller",
        "Decrease the page size"
    ],
    "list_tabs": [
        "What tabs are open",
        "Tell me which tabs I have",
        "List my browser tabs"
    ],
    "page_info": [
        "What website am I on",
        "Tell me the current page title",
        "Which webpage is this"
    ]
}

labels = []
sentences = []

for label, examples in EXAMPLES.items():
    for sentence in examples:
        labels.append(label)
        sentences.append(sentence)


def embed(texts):
    encoded = [tokenizer.encode(t) for t in texts]
    width = max(min(len(e.ids), 64) for e in encoded)
    pad = tokenizer.token_to_id("[PAD]") or 0

    ids = np.array(
        [e.ids[:width] + [pad] * max(0, width-len(e.ids)) for e in encoded], dtype=np.int64
    )

    mask = np.array(
        [e.attention_mask[:width] + [0] * max(0, width-len(e.attention_mask)) for e in encoded],
        dtype=np.int64
    )

    inputs = {
        "input_ids": ids,
        "attention_mask": mask,
        "token_type_ids": np.zeros_like(ids)
    }

    required = {
        item.name for item in session.get_inputs()
    }

    inputs = {
        k: v for k, v in inputs.items()
        if k in required
    }

    hidden = session.run(None, inputs)[0]

    expanded = mask[..., None]
    pooled = (hidden * expanded).sum(axis=1)

    pooled /= np.maximum(
        expanded.sum(axis=1), 1
    )

    pooled /= np.maximum(
        np.linalg.norm(
            pooled, axis=1, keepdims=True
        ), 1e-9
    )

    return pooled


def initialize():
    global session, tokenizer, reference_vectors

    if reference_vectors is not None:
        return

    start = time.monotonic()

    options = ort.SessionOptions()
    options.intra_op_num_threads = 2
    options.inter_op_num_threads = 1

    session = ort.InferenceSession(
        str(MODEL / "model.onnx"),
        sess_options=options,
        providers=["CPUExecutionProvider"]
    )

    tokenizer = Tokenizer.from_file(
        str(MODEL / "tokenizer.json")
    )

    if hasattr(tokenizer, "enable_truncation"):
        tokenizer.enable_truncation(max_length=64)

    reference_vectors = embed(sentences)

    event(
        "SEMANTIC_MODEL_LOADED",
        seconds=round(time.monotonic()-start, 3)
    )


def parse(text):
    # Avoid interpreting negative instructions
    # as positive browser commands.
    if re.search(
        r"\b(?:don't|do not|never|stop)\b",
        text, re.I
    ):
        return None

    initialize()

    vector = embed([text])[0]
    similarities = reference_vectors @ vector

    scores = {}

    for label, score in zip(labels, similarities):
        scores[label] = max(
            scores.get(label, -1), float(score)
        )

    ranked = sorted(
        scores.items(),
        key=lambda item: item[1],
        reverse=True
    )

    label, confidence = ranked[0]
    margin = confidence - ranked[1][1]

    event(
        "SEMANTIC_MATCH",
        intent=label,
        score=round(confidence, 3),
        margin=round(margin, 3),
        tokens=0
    )

    # Lower margin only for explicit, directionally unambiguous scrolling.
    direction = re.search(r"\b(up|down|upwards|downwards)\b", text, re.I)
    explicit_scroll = (label in ('scroll_up','scroll_down') and direction and
                       re.search(r'\bscroll\b', text, re.I) and
                       direction[1].lower().startswith(label.split('_')[1]))
    if confidence < (0.85 if explicit_scroll else 0.78) or margin < (0.035 if explicit_scroll else 0.08):
        return None

    if label == "scroll_down":
        return "scroll", 600

    if label == "scroll_up":
        return "scroll", -600

    return label, None
