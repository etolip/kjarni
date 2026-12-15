package kjarni

type options struct {
	quiet    bool
	device   string // "cpu" || "gpu"
	cacheDir string
	// A local model folder, used instead of the model name
	modelPath string

	// Indexer
	extensions    []string
	exclude       []string
	chunkSize     int
	chunkOverlap  int
	notRecursive  bool
	includeHidden bool

	// Transcriber
	language       string
	translate      bool
	wordTimestamps bool
	speakers       bool
	maxSpeakers    int
	prompt         string

	// Classifier
	labels     []string
	multiLabel bool

	// Translator
	from, to string

	// Summarizer
	minLength, maxLength int

	// Speaker
	voice      string
	speed      float32
	noFallback bool
	seed       uint64
}

// Option configures a classifier, embedder, or other kjarni component.
type Option func(*options)

// WithQuiet suppresses log output during model loading and inference.
func WithQuiet(quiet bool) Option {
	return func(o *options) {
		o.quiet = quiet
	}
}

// WithDevice sets the compute device. Supported values: "cpu", "gpu".
func WithDevice(device string) Option {
	return func(o *options) {
		o.device = device
	}
}

// WithCacheDir sets where models are downloaded to and loaded from.
func WithCacheDir(dir string) Option {
	return func(o *options) {
		o.cacheDir = dir
	}
}

// WithModelPath loads the model from a local folder, such as one downloaded
// from the Hugging Face Hub, instead of by name. Embedder, Classifier,
// Reranker, EntityRecognizer, Chat, Summarizer, Translator, Transcriber and
// Speaker accept it.
func WithModelPath(dir string) Option {
	return func(o *options) {
		o.modelPath = dir
	}
}

// WithExtensions limits an Indexer to files with these extensions, e.g. "md", "txt".
func WithExtensions(extensions ...string) Option {
	return func(o *options) {
		o.extensions = extensions
	}
}

// WithExclude makes an Indexer skip names or `*` patterns, e.g. "node_modules", "*.min.js".
func WithExclude(patterns ...string) Option {
	return func(o *options) {
		o.exclude = patterns
	}
}

// WithChunking sets an Indexer's chunk size and the overlap between chunks, in characters.
func WithChunking(size, overlap int) Option {
	return func(o *options) {
		o.chunkSize = size
		o.chunkOverlap = overlap
	}
}

// WithRecursive sets whether an Indexer descends into subdirectories (the default).
func WithRecursive(recursive bool) Option {
	return func(o *options) {
		o.notRecursive = !recursive
	}
}

// WithHidden makes an Indexer include hidden files and directories.
func WithHidden(include bool) Option {
	return func(o *options) {
		o.includeHidden = include
	}
}

// WithLanguage sets the spoken language for a Transcriber as an ISO code such as
// "en" or "is". Without it the language is detected from the audio.
func WithLanguage(language string) Option {
	return func(o *options) {
		o.language = language
	}
}

// WithTranslate makes a Transcriber translate the speech into English.
func WithTranslate(translate bool) Option {
	return func(o *options) {
		o.translate = translate
	}
}

// WithWordTimestamps makes a Transcriber time each word: segments then have
// Words.
func WithWordTimestamps(enabled bool) Option {
	return func(o *options) {
		o.wordTimestamps = enabled
	}
}

// WithSpeakers makes a Transcriber say who speaks: each segment and word gets
// a Speaker, and a segment is split where its speaker changes. It loads
// NVIDIA's Nemotron 3 Diarization with the model (a 400 MB download on first
// use), and times words as WithWordTimestamps does.
func WithSpeakers(enabled bool) Option {
	return func(o *options) {
		o.speakers = enabled
	}
}

// WithMaxSpeakers makes a Transcriber with WithSpeakers, or a Diarizer, name
// at most n speakers, for a recording known to have that few: the voices
// heard longest are kept, and the words of the others go to whoever is heard
// nearest them.
func WithMaxSpeakers(n int) Option {
	return func(o *options) {
		o.maxSpeakers = n
	}
}

// WithPrompt gives a Transcriber text to expect, such as the names, places
// and terms in the recording, spelled as they should be written. Whisper reads
// it as if it were said just before the recording; a sentence in the
// style of the transcript works better than a bare list. Qwen3-ASR reads it as
// its context. Kyutai takes no prompt.
func WithPrompt(text string) Option {
	return func(o *options) {
		o.prompt = text
	}
}

// WithLanguages sets a Translator's default source and target languages.
func WithLanguages(from, to string) Option {
	return func(o *options) {
		o.from = from
		o.to = to
	}
}

// WithSummaryLength bounds a Summarizer's output in tokens; 0 keeps the model's default.
func WithSummaryLength(min, max int) Option {
	return func(o *options) {
		o.minLength = min
		o.maxLength = max
	}
}

// WithVoice sets the voice a Speaker speaks in when a call names none:
// "af_heart" by default. Voices starting with a speak American English and b
// British; several separated by commas are mixed.
func WithVoice(voice string) Option {
	return func(o *options) {
		o.voice = voice
	}
}

// WithSpeed sets how fast a Speaker speaks when a call gives no speed: above 1
// is faster. 0 keeps the default, 1.
func WithSpeed(speed float32) Option {
	return func(o *options) {
		o.speed = speed
	}
}

// WithFallback sets whether a Speaker reads words its dictionaries lack, names
// mostly, with byt5-g2p (1.2 GB, downloaded with the model). On by default;
// off, such words are left out.
func WithFallback(on bool) Option {
	return func(o *options) {
		o.noFallback = !on
	}
}

// WithSeed sets the seed of the noise a Speaker's voice is made from. The same
// seed, text and voice give the same audio.
func WithSeed(seed uint64) Option {
	return func(o *options) {
		o.seed = seed
	}
}

func applyOptions(opts []Option) options {
	o := options{
		device: "cpu",
	}
	for _, opt := range opts {
		opt(&o)
	}
	return o
}

func deviceCode(device string) int32 {
	if device == "gpu" {
		return 1
	}
	return 0
}

func boolToInt(b bool) int32 {
	if b {
		return 1
	}
	return 0
}
// WithLabels names a Classifier's labels, in the order of the model's output.
// With a zero-shot model such as "minilm-zeroshot", they are the labels to
// choose from instead, any number of them.
func WithLabels(labels ...string) Option {
	return func(o *options) {
		o.labels = labels
	}
}

// WithMultiLabel makes a Classifier score each label on its own (sigmoid)
// instead of all together (softmax).
func WithMultiLabel(on bool) Option {
	return func(o *options) {
		o.multiLabel = on
	}
}
