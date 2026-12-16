"""Kjarni: run transformer models inside your program.

Embeddings, classification, reranking, search, chat, speech-to-text,
text to speech, summarization, translation, pronunciation and image search,
on a native engine whose output matches PyTorch. Models download on first use
and are cached, so everything after that works offline.

    from kjarni import Embedder

    e = Embedder("minilm-l6-v2")
    print(e.similarity("doctor", "physician"))  # 0.8598
"""

from .embedder import Embedder
from .classifier import Classifier
from .reranker import Reranker, RerankResult
from .ner import EntityRecognizer, Entity
from .indexer import Indexer, IndexStats, IndexInfo, SyncStats, Progress, CancelToken
from .searcher import Searcher, SearchResult, SearchMode
from .chat import Chat, Conversation, Turn
from . import models
from .models import DownloadProgress
from .transcriber import Transcriber, Transcript, Segment, Word, TranscriptionProgress, TranscriptionStage, LiveTranscription, LiveWord, segments_to_srt, segments_to_vtt
from .summarizer import Summarizer
from .translator import Translator
from .pronouncer import Pronouncer
from .speaker import Speaker, Speech
from .diarizer import Diarizer, Diarization, SpeakerTurn
from .image_index import ImageIndex, ImageHit, ScanReport
from .capture import Capture, AudioSource, AudioDevice, audio_devices
from ._ffi import version, KjarniException

__all__ = [
    # Models
    "Embedder",
    "Classifier",
    "Reranker",
    "RerankResult",
    "EntityRecognizer",
    "Entity",
    # RAG
    "Indexer",
    "IndexStats",
    "SyncStats",
    "IndexInfo",
    "Searcher",
    "SearchResult",
    "SearchMode",
    # Generation
    "Chat",
    "Conversation",
    "Turn",
    "Summarizer",
    "Translator",
    "Pronouncer",
    # Speech
    "Transcriber",
    "Transcript",
    "Segment",
    "Word",
    "Speaker",
    "Speech",
    "Diarizer",
    "Diarization",
    "SpeakerTurn",
    "models",
    "DownloadProgress",
    "TranscriptionProgress",
    "TranscriptionStage",
    "LiveTranscription",
    "LiveWord",
    "segments_to_srt",
    "segments_to_vtt",
    # Audio capture
    "Capture",
    "AudioSource",
    "AudioDevice",
    "audio_devices",
    # Images
    "ImageIndex",
    "ImageHit",
    "ScanReport",
    # Utilities
    "Progress",
    "CancelToken",
    "version",
    "KjarniException",
]

__version__ = version()