package kjarni

import (
	"fmt"
	"runtime"
	"sync"
	"unsafe"

	"github.com/ebitengine/purego"
)

// C struct layouts

type ffiClassifierConfig struct {
	Device    int32
	_         int32 // padding
	CacheDir  uintptr
	ModelName uintptr
	ModelPath uintptr
	Labels    uintptr
	NumLabels uintptr
	MultiLabel int32
	Quiet     int32
}

type ffiClassResult struct {
	Label uintptr
	Score float32
	_     [4]byte // padding to 16 bytes
}

type ffiClassResults struct {
	Results uintptr
	Len     uintptr
}

type ffiEmbedderConfig struct {
	Device    int32
	_         int32 // padding
	CacheDir  uintptr
	ModelName uintptr
	ModelPath uintptr
	Normalize int32
	Quiet     int32
}

type ffiFloatArray struct {
	Data uintptr
	Len  uintptr
}

type ffiFloat2DArray struct {
	Data uintptr
	Rows uintptr
	Cols uintptr
}

type ffiRerankerConfig struct {
	Device    int32
	_         int32 // padding
	CacheDir  uintptr
	ModelName uintptr
	ModelPath uintptr
	Quiet     int32
	_2        int32 // padding
}

type ffiRerankResult struct {
	Index uintptr
	Score float32
	_     [4]byte // padding
}

type ffiRerankResults struct {
	Results uintptr
	Len     uintptr
}

var (
	ffiOnce sync.Once

	// Error handling
	_lastErrorMessage func() uintptr
	_clearError       func()

	// Classifier
	_classifierNewSym  uintptr
	_classifierFree    func(handle uintptr)
	_classifierClassifySym uintptr
	_classifierNumLabels func(handle uintptr) uintptr
	_classResultsFree  func(results uintptr, len uintptr)

	// Embedder
	_embedderNewSym    uintptr
	_embedderFree      func(handle uintptr)
	_embedderEncodeSym uintptr
	_embedderEncodeBatchSym uintptr
	_embedderSimilaritySym uintptr
	_embedderDim       func(handle uintptr) uintptr
	_floatArrayFree    func(data uintptr, len uintptr)
	_float2DArrayFree  func(data uintptr, rows uintptr, cols uintptr)

	// Reranker
	_rerankerNewSym    uintptr
	_rerankerFree      func(handle uintptr)
	_rerankerScoreSym  uintptr
	_rerankerRerankSym uintptr
	_rerankerRerankTopKSym uintptr
	_rerankResultsFree func(results uintptr, len uintptr)

	// Indexer
	_indexerNewSym    uintptr
	_indexerFree      func(handle uintptr)
	_indexerCreateSym uintptr

	// Searcher
	_searcherNewSym              uintptr
	_searcherFree                func(handle uintptr)
	_searcherSearchWithOptionsSym uintptr

	// Cosine similarity
	_cosineSimilarity func(a unsafe.Pointer, b unsafe.Pointer, len uintptr) float32

	// Chat
	_chatNewSym              uintptr
	_chatFree                func(handle uintptr)
	_chatSendSym             uintptr
	_chatStreamSym           uintptr
	_chatModelNameSym        uintptr
	_chatContextSizeSym      uintptr
	_chatCountTokensSym      uintptr
	_chatConversationNewSym  uintptr
	_chatConversationFree    func(handle uintptr)
	_chatConversationSendSym   uintptr
	_chatConversationStreamSym uintptr
	_chatConversationLenSym    uintptr
	_chatConversationClearSym  uintptr

	// String free (needed for chat results)
	_stringFreeSym uintptr

	// Chat with caller-held history
	_chatSendWithHistorySym   uintptr
	_chatStreamWithHistorySym uintptr

	// Indexer additions
	_indexerAddSym uintptr

	// Batch classification
	_classifierClassifyBatchSym uintptr
	_classBatchFreeSym          uintptr

	// Transcriber
	_transcriberNewSym            uintptr
	_transcriberFree              func(handle uintptr)
	_transcriberTranscribeFileSym uintptr
	_transcriberTranscribePCMSym  uintptr
	_transcriptionFreeSym         uintptr
	_transcriberLiveSym           uintptr
	_livePushSym                  uintptr
	_liveFinishSym                uintptr
	_liveFreeSym                  uintptr
	_liveWordsFreeSym             uintptr
	_audioDevicesSym              uintptr
	_audioDevicesFreeSym          uintptr
	_captureOpenSym               uintptr
	_captureSampleRateSym         uintptr
	_captureDeviceNameSym         uintptr
	_captureReadSym               uintptr
	_captureStopSym               uintptr
	_captureFreeSym               uintptr
	// Subtitle helpers: optional so an un-rebuilt embedded binary still loads.
	_transcriptionToSRTSym uintptr
	_transcriptionToVTTSym uintptr
	// Newer than the rest: a library without them still loads, and the
	// functions that need them say what is missing.
	_transcriptionSRTSym uintptr
	_transcriptionVTTSym uintptr
	_indexRemoveSym      uintptr
	_indexerSyncSym      uintptr
	// Progress and cancellation for a transcription.
	_transcriberTranscribeFileWithSym uintptr
	_transcriberTranscribePCMWithSym  uintptr
	_cancelTokenNewSym                uintptr
	_cancelTokenCancelSym             uintptr
	_cancelTokenFreeSym               uintptr
	// The model cache.
	_modelIsDownloadedSym  uintptr
	_modelDownloadBytesSym uintptr
	_modelDownloadSym      uintptr
	_modelsCacheDirSym     uintptr
	_modelsSetCacheDirSym  uintptr
	_modelsSetAutoDlSym    uintptr
	_modelsAutoDlSym       uintptr
	_modelFolderSym        uintptr
	_modelBytesOnDiskSym   uintptr
	_modelIsPartialSym     uintptr
	_modelDeleteSym        uintptr
	_modelImportSym        uintptr

	// Summarizer
	_summarizerNewSym       uintptr
	_summarizerFree         func(handle uintptr)
	_summarizerSummarizeSym uintptr

	// Translator
	_translatorNewSym       uintptr
	_translatorFree         func(handle uintptr)
	_translatorTranslateSym uintptr

	// Image search. Absent from a library built without the image-io feature,
	// so a failed lookup leaves these zero and NewImageIndex reports it.
	_imageIndexNewSym          uintptr
	_imageIndexFreeSym         uintptr
	_imageIndexAddSym          uintptr
	_imageIndexAddDirectorySym uintptr
	_imageIndexSearchSym       uintptr
	_imageResultsFreeSym       uintptr
	_imageIndexSaveSym         uintptr
	_imageIndexLoadSym         uintptr
	_imageIndexLenSym          uintptr

	// Named entities. Optional, as image search is: a library from before
	// NER leaves these zero and NewEntityRecognizer reports it.
	_nerNewSym       uintptr
	_nerFreeSym      uintptr
	_nerRecognizeSym uintptr
	_entitiesFreeSym uintptr

	// Pronunciation. Optional too: a library from before it leaves these zero
	// and NewPronouncer reports it.
	_pronouncerNewSym            uintptr
	_pronouncerFreeSym           uintptr
	_pronouncerPronounceSym      uintptr
	_pronouncerPronounceBatchSym uintptr
	_stringArrayFreeSym          uintptr

	// Speaker diarization on its own. Optional too: a library from before it
	// leaves these zero and NewDiarizer reports it.
	_diarizerNewSym          uintptr
	_diarizerFreeSym         uintptr
	_diarizerDiarizeFileSym  uintptr
	_diarizerDiarizeAudioSym uintptr
	_diarizationToRttmSym    uintptr
	_diarizationFreeSym      uintptr

	// Text to speech. Optional too: a library from before it leaves these
	// zero and NewSpeaker reports it.
	_speakerNewSym           uintptr
	_speakerFreeSym          uintptr
	_speakerSpeakSym         uintptr
	_speakerSpeakPhonemesSym uintptr
	_speakerStreamSym        uintptr
	_speakerPhonemesSym      uintptr
	_speakerPronounceSym     uintptr
	_speakerLoadLexiconSym   uintptr
	_speakerVoicesSym        uintptr
	_speakerSampleRateSym    uintptr
	_audioFreeSym            uintptr
	_audioToWavSym           uintptr
)

func initFFI() error {
	handle, err := loadLibrary()
	if err != nil {
		return err
	}

	// Error handling
	purego.RegisterLibFunc(&_lastErrorMessage, handle, "kjarni_last_error_message")
	purego.RegisterLibFunc(&_clearError, handle, "kjarni_clear_error")

	// Classifier
	_classifierNewSym, err = symbol(handle, "kjarni_classifier_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_classifierFree, handle, "kjarni_classifier_free")
	_classifierClassifySym, err = symbol(handle, "kjarni_classifier_classify")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_classifierNumLabels, handle, "kjarni_classifier_num_labels")

	// class_results_free takes the struct by value (2 fields: ptr + len)
	_classResultsFreeSym, err := symbol(handle, "kjarni_class_results_free")
	if err != nil {
		return err
	}
	_ = _classResultsFreeSym // used via SyscallN
	// Store it 
	_classResultsFreeSymGlobal = _classResultsFreeSym

	// Embedder
	_embedderNewSym, err = symbol(handle, "kjarni_embedder_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_embedderFree, handle, "kjarni_embedder_free")
	_embedderEncodeSym, err = symbol(handle, "kjarni_embedder_encode")
	if err != nil {
		return err
	}
	_embedderEncodeBatchSym, err = symbol(handle, "kjarni_embedder_encode_batch")
	if err != nil {
		return err
	}
	_embedderSimilaritySym, err = symbol(handle, "kjarni_embedder_similarity")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_embedderDim, handle, "kjarni_embedder_dim")

	floatArrayFreeSym, err := symbol(handle, "kjarni_float_array_free")
	if err != nil {
		return err
	}
	_floatArrayFreeSym = floatArrayFreeSym

	float2DArrayFreeSym, err := symbol(handle, "kjarni_float_2d_array_free")
	if err != nil {
		return err
	}
	_float2DArrayFreeSym = float2DArrayFreeSym

	// Reranker
	_rerankerNewSym, err = symbol(handle, "kjarni_reranker_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_rerankerFree, handle, "kjarni_reranker_free")
	_rerankerScoreSym, err = symbol(handle, "kjarni_reranker_score")
	if err != nil {
		return err
	}
	_rerankerRerankSym, err = symbol(handle, "kjarni_reranker_rerank")
	if err != nil {
		return err
	}
	_rerankerRerankTopKSym, err = symbol(handle, "kjarni_reranker_rerank_top_k")
	if err != nil {
		return err
	}

	rerankResultsFreeSym, err := symbol(handle, "kjarni_rerank_results_free")
	if err != nil {
		return err
	}
	_rerankResultsFreeSym = rerankResultsFreeSym

	// Indexer
	_indexerNewSym, err = symbol(handle, "kjarni_indexer_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_indexerFree, handle, "kjarni_indexer_free")
	_indexerCreateSym, err = symbol(handle, "kjarni_indexer_create")
	if err != nil {
		return err
	}

	// Searcher
	_searcherNewSym, err = symbol(handle, "kjarni_searcher_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_searcherFree, handle, "kjarni_searcher_free")
	_searcherSearchWithOptionsSym, err = symbol(handle, "kjarni_searcher_search_with_options")
	if err != nil {
		return err
	}

	searchResultsFreeSym, err := symbol(handle, "kjarni_search_results_free")
	if err != nil {
		return err
	}
	_searchResultsFreeSym = searchResultsFreeSym

	// Chat
	_chatNewSym, err = symbol(handle, "kjarni_chat_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_chatFree, handle, "kjarni_chat_free")
	_chatSendSym, err = symbol(handle, "kjarni_chat_send")
	if err != nil {
		return err
	}
	_chatStreamSym, err = symbol(handle, "kjarni_chat_stream")
	if err != nil {
		return err
	}
	_chatModelNameSym, err = symbol(handle, "kjarni_chat_model_name")
	if err != nil {
		return err
	}
	_chatContextSizeSym, err = symbol(handle, "kjarni_chat_context_size")
	if err != nil {
		return err
	}
	// Optional, so a library built before it still loads.
	_chatCountTokensSym, _ = symbol(handle, "kjarni_chat_count_tokens")
	_chatConversationNewSym, err = symbol(handle, "kjarni_chat_conversation_new")
	if err != nil {
		return err
	}
	purego.RegisterLibFunc(&_chatConversationFree, handle, "kjarni_chat_conversation_free")
	_chatConversationSendSym, err = symbol(handle, "kjarni_chat_conversation_send")
	if err != nil {
		return err
	}
	_chatConversationStreamSym, err = symbol(handle, "kjarni_chat_conversation_stream")
	if err != nil {
		return err
	}
	_chatConversationLenSym, err = symbol(handle, "kjarni_chat_conversation_len")
	if err != nil {
		return err
	}
	_chatConversationClearSym, err = symbol(handle, "kjarni_chat_conversation_clear")
	if err != nil {
		return err
	}

	// String free
	_stringFreeSym, err = symbol(handle, "kjarni_string_free")
	if err != nil {
		return err
	}

	if _chatSendWithHistorySym, err = symbol(handle, "kjarni_chat_send_with_history"); err != nil {
		return err
	}
	if _chatStreamWithHistorySym, err = symbol(handle, "kjarni_chat_stream_with_history"); err != nil {
		return err
	}
	if _indexerAddSym, err = symbol(handle, "kjarni_indexer_add"); err != nil {
		return err
	}
	if _classifierClassifyBatchSym, err = symbol(handle, "kjarni_classifier_classify_batch"); err != nil {
		return err
	}
	if _classBatchFreeSym, err = symbol(handle, "kjarni_class_batch_free"); err != nil {
		return err
	}

	// Transcriber
	if _transcriberNewSym, err = symbol(handle, "kjarni_transcriber_new"); err != nil {
		return err
	}
	purego.RegisterLibFunc(&_transcriberFree, handle, "kjarni_transcriber_free")
	if _transcriberTranscribeFileSym, err = symbol(handle, "kjarni_transcriber_transcribe_file"); err != nil {
		return err
	}
	if _transcriberTranscribePCMSym, err = symbol(handle, "kjarni_transcriber_transcribe_pcm"); err != nil {
		return err
	}
	if _transcriptionFreeSym, err = symbol(handle, "kjarni_transcription_free"); err != nil {
		return err
	}
	_transcriptionToSRTSym, _ = symbol(handle, "kjarni_transcription_to_srt")
	// Live transcription is newer than the rest; a library without it still
	// loads, and Live says what is missing.
	_transcriberLiveSym, _ = symbol(handle, "kjarni_transcriber_live")
	_livePushSym, _ = symbol(handle, "kjarni_live_push")
	_liveFinishSym, _ = symbol(handle, "kjarni_live_finish")
	_liveFreeSym, _ = symbol(handle, "kjarni_live_free")
	_liveWordsFreeSym, _ = symbol(handle, "kjarni_live_words_free")
	// Audio capture likewise: NewCapture says what is missing.
	_audioDevicesSym, _ = symbol(handle, "kjarni_audio_devices")
	_audioDevicesFreeSym, _ = symbol(handle, "kjarni_audio_devices_free")
	_captureOpenSym, _ = symbol(handle, "kjarni_capture_open")
	_captureSampleRateSym, _ = symbol(handle, "kjarni_capture_sample_rate")
	_captureDeviceNameSym, _ = symbol(handle, "kjarni_capture_device_name")
	_captureReadSym, _ = symbol(handle, "kjarni_capture_read")
	_captureStopSym, _ = symbol(handle, "kjarni_capture_stop")
	_captureFreeSym, _ = symbol(handle, "kjarni_capture_free")
	_transcriptionToVTTSym, _ = symbol(handle, "kjarni_transcription_to_vtt")
	_transcriptionSRTSym, _ = symbol(handle, "kjarni_transcription_srt")
	_transcriptionVTTSym, _ = symbol(handle, "kjarni_transcription_vtt")
	_indexRemoveSym, _ = symbol(handle, "kjarni_index_remove")
	_indexerSyncSym, _ = symbol(handle, "kjarni_indexer_sync")
	_transcriberTranscribeFileWithSym, _ = symbol(handle, "kjarni_transcriber_transcribe_file_with")
	_transcriberTranscribePCMWithSym, _ = symbol(handle, "kjarni_transcriber_transcribe_pcm_with")
	_cancelTokenNewSym, _ = symbol(handle, "kjarni_cancel_token_new")
	_cancelTokenCancelSym, _ = symbol(handle, "kjarni_cancel_token_cancel")
	_cancelTokenFreeSym, _ = symbol(handle, "kjarni_cancel_token_free")
	_modelIsDownloadedSym, _ = symbol(handle, "kjarni_model_is_downloaded")
	_modelDownloadBytesSym, _ = symbol(handle, "kjarni_model_download_bytes")
	_modelDownloadSym, _ = symbol(handle, "kjarni_model_download")
	_modelsCacheDirSym, _ = symbol(handle, "kjarni_models_cache_dir")
	_modelsSetCacheDirSym, _ = symbol(handle, "kjarni_models_set_cache_dir")
	_modelsSetAutoDlSym, _ = symbol(handle, "kjarni_models_set_auto_download")
	_modelsAutoDlSym, _ = symbol(handle, "kjarni_models_auto_download")
	_modelFolderSym, _ = symbol(handle, "kjarni_model_folder")
	_modelBytesOnDiskSym, _ = symbol(handle, "kjarni_model_bytes_on_disk")
	_modelIsPartialSym, _ = symbol(handle, "kjarni_model_is_partial")
	_modelDeleteSym, _ = symbol(handle, "kjarni_model_delete")
	_modelImportSym, _ = symbol(handle, "kjarni_model_import")

	// Summarizer
	if _summarizerNewSym, err = symbol(handle, "kjarni_summarizer_new"); err != nil {
		return err
	}
	purego.RegisterLibFunc(&_summarizerFree, handle, "kjarni_summarizer_free")
	if _summarizerSummarizeSym, err = symbol(handle, "kjarni_summarizer_summarize"); err != nil {
		return err
	}

	// Translator
	if _translatorNewSym, err = symbol(handle, "kjarni_translator_new"); err != nil {
		return err
	}
	purego.RegisterLibFunc(&_translatorFree, handle, "kjarni_translator_free")
	if _translatorTranslateSym, err = symbol(handle, "kjarni_translator_translate"); err != nil {
		return err
	}

	// Image search: optional, so lookup failures are not errors.
	_imageIndexNewSym, _ = symbol(handle, "kjarni_image_index_new")
	_imageIndexFreeSym, _ = symbol(handle, "kjarni_image_index_free")
	_imageIndexAddSym, _ = symbol(handle, "kjarni_image_index_add")
	_imageIndexAddDirectorySym, _ = symbol(handle, "kjarni_image_index_add_directory")
	_imageIndexSearchSym, _ = symbol(handle, "kjarni_image_index_search")
	_imageResultsFreeSym, _ = symbol(handle, "kjarni_image_results_free")
	_imageIndexSaveSym, _ = symbol(handle, "kjarni_image_index_save")
	_imageIndexLoadSym, _ = symbol(handle, "kjarni_image_index_load")
	_imageIndexLenSym, _ = symbol(handle, "kjarni_image_index_len")

	_nerNewSym, _ = symbol(handle, "kjarni_ner_new")
	_nerFreeSym, _ = symbol(handle, "kjarni_ner_free")
	_nerRecognizeSym, _ = symbol(handle, "kjarni_ner_recognize")
	_entitiesFreeSym, _ = symbol(handle, "kjarni_entities_free")

	_pronouncerNewSym, _ = symbol(handle, "kjarni_pronouncer_new")
	_pronouncerFreeSym, _ = symbol(handle, "kjarni_pronouncer_free")
	_pronouncerPronounceSym, _ = symbol(handle, "kjarni_pronouncer_pronounce")
	_pronouncerPronounceBatchSym, _ = symbol(handle, "kjarni_pronouncer_pronounce_batch")
	_stringArrayFreeSym, _ = symbol(handle, "kjarni_string_array_free")

	_diarizerNewSym, _ = symbol(handle, "kjarni_diarizer_new")
	_diarizerFreeSym, _ = symbol(handle, "kjarni_diarizer_free")
	_diarizerDiarizeFileSym, _ = symbol(handle, "kjarni_diarizer_diarize_file")
	_diarizerDiarizeAudioSym, _ = symbol(handle, "kjarni_diarizer_diarize_audio")
	_diarizationToRttmSym, _ = symbol(handle, "kjarni_diarization_to_rttm")
	_diarizationFreeSym, _ = symbol(handle, "kjarni_diarization_free")

	_speakerNewSym, _ = symbol(handle, "kjarni_speaker_new")
	_speakerFreeSym, _ = symbol(handle, "kjarni_speaker_free")
	_speakerSpeakSym, _ = symbol(handle, "kjarni_speaker_speak")
	_speakerSpeakPhonemesSym, _ = symbol(handle, "kjarni_speaker_speak_phonemes")
	_speakerStreamSym, _ = symbol(handle, "kjarni_speaker_stream")
	_speakerPhonemesSym, _ = symbol(handle, "kjarni_speaker_phonemes")
	_speakerPronounceSym, _ = symbol(handle, "kjarni_speaker_pronounce")
	_speakerLoadLexiconSym, _ = symbol(handle, "kjarni_speaker_load_lexicon")
	_speakerVoicesSym, _ = symbol(handle, "kjarni_speaker_voices")
	_speakerSampleRateSym, _ = symbol(handle, "kjarni_speaker_sample_rate")
	_audioFreeSym, _ = symbol(handle, "kjarni_audio_free")
	_audioToWavSym, _ = symbol(handle, "kjarni_audio_to_wav")

	return nil
}

// Symbols stored for SyscallN usage
var (
	_classResultsFreeSymGlobal uintptr
	_floatArrayFreeSym         uintptr
	_float2DArrayFreeSym       uintptr
	_rerankResultsFreeSym      uintptr
	_searchResultsFreeSym      uintptr
)

// convert Go string to null-terminated C string, returns pointer and cleanup func
func cString(s string) (uintptr, func()) {
	b := append([]byte(s), 0)
	ptr := unsafe.Pointer(&b[0])
	// prevent GC from collecting the slice while we use the pointer
	return uintptr(ptr), func() {
		_ = b
	}
}

// get last error message from FFI
func lastError(code int32) error {
	ptr := _lastErrorMessage()
	if ptr == 0 {
		return &KjarniError{
			Code:    ErrorCode(code),
			Message: "unknown error",
		}
	}
	msg := goString(ptr)
	return &KjarniError{
		Code:    ErrorCode(code),
		Message: msg,
	}
}

// read null-terminated C string from pointer
func goString(ptr uintptr) string {
	if ptr == 0 {
		return ""
	}
	p := unsafe.Pointer(ptr)
	n := 0
	for *(*byte)(unsafe.Add(p, n)) != 0 {
		n++
	}
	// One copy, rather than a bounds-checked read per byte into a second buffer.
	return string(unsafe.Slice((*byte)(p), n))
}

// callWithStruct calls a C function whose only parameter is a struct passed by
// value, such as kjarni_float_array_free(KjarniFloatArray).
//
// purego.SyscallN takes machine words, so the struct has to be laid out the way
// the platform ABI would pass it:
//
//   - Windows x64 passes any struct larger than 8 bytes as a pointer to a copy.
//   - System V x86-64 passes a struct of up to 16 bytes in two registers, and a
//     larger one on the stack, after the six integer argument registers.
//
// Passing &s everywhere, as these bindings used to, is only right on Windows. On
// Linux the callee read the pointer as the struct's data field and an unrelated
// register as its length, so every result it was asked to free was leaked.
func callWithStruct(sym uintptr, s unsafe.Pointer, size uintptr) {
	if runtime.GOOS == "windows" {
		purego.SyscallN(sym, uintptr(s))
		return
	}
	words := unsafe.Slice((*uintptr)(s), (size+7)/8)
	if size <= 16 {
		purego.SyscallN(sym, words...)
		return
	}
	args := make([]uintptr, 6, 6+len(words))
	purego.SyscallN(sym, append(args, words...)...)
}

// ensureInit loads the library once, for constructors.
func ensureInit() error {
	var initErr error
	ffiOnce.Do(func() { initErr = initFFI() })
	if initErr != nil {
		return fmt.Errorf("initializing kjarni: %w", initErr)
	}
	return nil
}

// cStringOrNull is cString, but NULL for "", which the C API reads as "use the
// default".
func cStringOrNull(s string) (uintptr, func()) {
	if s == "" {
		return 0, func() {}
	}
	return cString(s)
}

// takeString copies a string the engine allocated and frees it.
func takeString(ptr uintptr) string {
	if ptr == 0 {
		return ""
	}
	s := goString(ptr)
	purego.SyscallN(_stringFreeSym, ptr)
	return s
}

// cStringArray converts strings to a C `const char* const*`. The returned func
// keeps the backing memory alive and must be deferred.
func cStringArray(items []string) (uintptr, func()) {
	if len(items) == 0 {
		return 0, func() {}
	}
	ptrs := make([]uintptr, len(items))
	keeps := make([]func(), len(items))
	for i, s := range items {
		ptrs[i], keeps[i] = cString(s)
	}
	return uintptr(unsafe.Pointer(&ptrs[0])), func() {
		for _, k := range keeps {
			k()
		}
		runtime.KeepAlive(ptrs)
	}
}

// Streaming.
//
// purego never releases a callback and allows about two thousand per process, so
// creating one per Stream call, as these bindings used to, panicked a long-running
// program after that many streamed replies. One trampoline is created instead,
// and each call is told apart by the user_data the C API hands back.

var (
	streamOnce sync.Once
	streamCB   uintptr
	streamMu   sync.Mutex
	streamFns  = map[uintptr]func(string) bool{}
	streamNext uintptr
)

// registerStream returns the shared callback and the user_data identifying
// onToken; release must be called once the native call has returned.
func registerStream(onToken func(string) bool) (cb uintptr, userData uintptr, release func()) {
	streamOnce.Do(func() {
		streamCB = purego.NewCallback(func(textPtr uintptr, userData uintptr) uintptr {
			streamMu.Lock()
			fn := streamFns[userData]
			streamMu.Unlock()
			if fn == nil || !fn(goString(textPtr)) {
				return 0 // stop
			}
			return 1 // continue
		})
	})
	streamMu.Lock()
	streamNext++
	id := streamNext
	streamFns[id] = onToken
	streamMu.Unlock()
	return streamCB, id, func() {
		streamMu.Lock()
		delete(streamFns, id)
		streamMu.Unlock()
	}
}
