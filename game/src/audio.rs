use crate::{foley, score};
/**----------------------------------------------------------------------
 *!  Audio asset management: loads all game sounds from embedded bytes.
 *?  Uses embedded OGG assets for authored sounds and procedural generation
 *?  for synth UI/menu audio.
 *?  Sound data is loaded once during init and stored for the game lifetime.
 *----------------------------------------------------------------------**/
use cadence::{EuclideanPattern, Lfsr, MarkovChain, Transport};
use engine::{
    AudioManager, AudioTrack, StaticSoundData, UiAudioEvent, load_sound_data,
    sound_data_from_mono_samples, sound_data_from_stereo_frames,
};
use resonance::patch::{Patch, PatchVoice};
use resonance::sound::{Curve, FilterMode, Layer, SoundSpec, SoundVoice, Waveform};

const UI_SAMPLE_RATE: u32 = 48_000;
const MENU_SAMPLE_RATE: u32 = 48_000;
const MENU_BPM: f32 = 108.0;
const MENU_STEPS: usize = 64;
const MENU_TAIL_MS: f32 = 700.0;
const MENU_PATCH_VOICES: usize = 14;
const MENU_SOUND_VOICES: usize = 24;
const GAME_SAMPLE_RATE: u32 = 48_000;
const GAME_BPM: f32 = 112.0;
const GAME_STEPS: usize = 128;
const GAME_TAIL_MS: f32 = 900.0;
const GAME_PATCH_VOICES: usize = 16;
const GAME_SOUND_VOICES: usize = 28;

//? Game-specific one-shot audio events, produced during gameplay and drained per frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AudioEvent {
    Jump,
    Land,
    Dash,
    Run,
    WallGrab,
    Swing,
    Hit,
    Parry,
    Stagger,
    Death,
    Respawn,
    GrappleStatic,
    GrappleEnemy,
    Projectile,
    ProjectileBounce,
    RunStop,
    //? A parried strike rings a bell note: an index into the floor's scale.
    ParryNote(u8),
    //? A Ringer's blow landing on the beat: the call.
    Strike,
    //? The floor's beat, a distant hammer, while a fight is on.
    Beat,
    //? Menus: a plate's bell, quieter, on the UI track.
    MenuNote(u8),
    //? A Caster's ladle, a molten drop going out, a blade turned by a Bearer's bell.
    Fling,
    Splash,
    Wings,
    Leather,
    Squeak,
    Turned,
    //? A drop hammer landing.
    Hammer,
    //? The great bell: tolled by the founder, ringing once as it lands, cracking.
    Toll,
    GreatBell,
    Crack,
    //? Her long note, let go.
    Boom,
}

//? A sound, made or still to be made. Native makes them all at once on its threads; the web
//? build has none, so it makes at boot what the splash plays and the rest a piece at a time
//? between frames (`AudioAssets::work`). One wanted before its turn is made there and then.
pub struct Sound(Stage);

enum Stage {
    Made(Option<StaticSoundData>),
    Score(score::Making),
    Layers(foley::Layers),
    Whole(fn() -> Option<StaticSoundData>),
}

impl Sound {
    fn made(data: Option<StaticSoundData>) -> Self {
        Self(Stage::Made(data))
    }

    //? Made on the web build when its turn comes, at once on native.
    fn whole(make: fn() -> Option<StaticSoundData>) -> Self {
        if cfg!(target_arch = "wasm32") {
            Self(Stage::Whole(make))
        } else {
            Self::made(make())
        }
    }

    fn score(making: score::Making) -> Self {
        Self(Stage::Score(making))
    }

    fn layers(layers: foley::Layers) -> Self {
        Self(Stage::Layers(layers))
    }

    //? A piece of the work; whether it is made now.
    fn step(&mut self) -> bool {
        let done = match &mut self.0 {
            Stage::Made(_) => return true,
            Stage::Score(m) => m.step(),
            Stage::Layers(l) => l.step(),
            Stage::Whole(_) => true,
        };
        if done {
            self.finish();
        }
        done
    }

    fn finish(&mut self) {
        let stage = std::mem::replace(&mut self.0, Stage::Made(None));
        self.0 = Stage::Made(match stage {
            Stage::Made(data) => data,
            Stage::Score(m) => rendered(m.finish()),
            Stage::Layers(l) => rendered(l.finish()),
            Stage::Whole(make) => make(),
        });
    }

    //? The sound, made now if it was not yet.
    pub fn get(&mut self) -> Option<&StaticSoundData> {
        if !matches!(self.0, Stage::Made(_)) {
            log::debug!("a sound was wanted before its turn: made now");
            self.finish();
        }
        match &self.0 {
            Stage::Made(data) => data.as_ref(),
            _ => None,
        }
    }
}

//? Which sound: what `work` keeps its list of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Slot {
    Event(AudioEvent),
    Ui(UiAudioEvent),
    WallSlide,
    Ambient,
    Start,
    Music,
    Bell(usize, usize),
    Drone(usize),
    Voice(score::Voice),
}

pub struct AudioAssets {
    pub start_audio: Sound,
    pub bg_music: Sound,
    pub ambient_audio: Sound,
    pub ui_hover: Sound,
    pub ui_click: Sound,
    pub ui_tab_change: Sound,
    pub ui_checkbox_on: Sound,
    pub ui_checkbox_off: Sound,
    pub sfx_jump: Sound,
    pub sfx_land: Sound,
    pub sfx_dash: Sound,
    pub sfx_run: Sound,
    pub sfx_wall_grab: Sound,
    pub sfx_wall_slide: Sound,
    pub sfx_swing: Sound,
    pub sfx_hit: Sound,
    pub sfx_parry: Sound,
    pub sfx_stagger: Sound,
    pub sfx_death: Sound,
    pub sfx_respawn: Sound,
    pub sfx_grapple_static: Sound,
    pub sfx_grapple_enemy: Sound,
    pub sfx_projectile: Sound,
    pub sfx_projectile_bounce: Sound,
    //? Bell notes for parries, one per step of the floor's scale.
    pub bell_notes: Vec<Vec<Sound>>,
    //? The score (score.rs): its drone, and a sound for every note it can ask for.
    pub sfx_fling: Sound,
    pub sfx_splash: Sound,
    pub sfx_wings: Sound,
    pub sfx_leather: Sound,
    pub sfx_squeak: Sound,
    pub sfx_turned: Sound,
    pub sfx_hammer: Sound,
    pub sfx_toll: Sound,
    pub sfx_great_bell: Sound,
    pub sfx_crack: Sound,
    pub sfx_boom: Sound,
    //* One per floor's piece, like `bell_notes`.
    pub drones: Vec<Sound>,
    //? Which floor's piece is playing.
    pub piece: usize,
    pub score_voices: std::collections::HashMap<score::Voice, Sound>,
    pub sfx_strike: Sound,
    pub sfx_beat: Sound,
    //? What is still to be made, in the order it is made (the web build).
    later: std::collections::VecDeque<Slot>,
    //* The title's tune: made before anything else, painting included.
    tune: Vec<score::Voice>,
}

fn ogg(bytes: &'static [u8]) -> Option<StaticSoundData> {
    load_sound_data(bytes)
}

impl AudioAssets {
    //? Everything made now: native, with a thread for each core.
    pub fn load() -> Self {
        let mut me = Self::unmade();
        me.bell_notes = score::pieces()
            .iter()
            .map(|p| {
                let bells = score::parry_bells(p).into_iter().map(rendered);
                bells.map(Sound::made).collect()
            })
            .collect();
        me.drones = score::together(score::pieces(), |p| rendered(score::drone(p)))
            .into_iter()
            .map(Sound::made)
            .collect();
        me.score_voices = score::instruments()
            .into_iter()
            .map(|(v, f)| (v, Sound::made(rendered(f))))
            .collect();
        me.sfx_great_bell = Sound::made(rendered(foley::great_bell()));
        me.sfx_boom = Sound::made(rendered(foley::boom()));
        me
    }

    //? The web build: what the splash plays now, the rest in turn (`work`). `floor` is the
    //? one she will start on, so its sounds come first after the overture's.
    pub fn boot(floor: Option<usize>) -> Self {
        let pieces = score::pieces();
        let mut me = Self::unmade();
        me.bell_notes = pieces
            .iter()
            .map(|p| {
                let bells = p.bells.iter().map(|&b| score::Making::parry_bell(b));
                bells.map(Sound::score).collect()
            })
            .collect();
        me.drones = pieces
            .iter()
            .map(|p| Sound::score(score::Making::drone(p)))
            .collect();
        me.score_voices = score::voices()
            .into_iter()
            .map(|v| (v, Sound::score(score::Making::voice(v))))
            .collect();
        me.sfx_great_bell = Sound::layers(foley::great_bell_layers());
        me.sfx_boom = Sound::layers(foley::boom_layers());

        let overture: Vec<_> = crate::overture::voices();
        let mut later = Vec::new();
        //* The splash: the tower's drone and its two low notes, at once.
        let now = [
            Slot::Ambient,
            Slot::Drone(0),
            Slot::Voice(overture[0]),
            Slot::Voice(overture[1]),
        ];
        //? Then the rest of the overture, in the order it plays, and the title's bells.
        later.extend(overture.iter().map(|&v| Slot::Voice(v)));
        later.extend((0..pieces[0].bells.len()).map(|i| Slot::Bell(0, i)));
        //? What she hears as soon as she plays.
        use AudioEvent as E;
        later.extend(
            [
                E::Land,
                E::WallGrab,
                E::Hit,
                E::Death,
                E::GrappleStatic,
                E::GrappleEnemy,
                E::Swing,
                E::Jump,
                E::Dash,
                E::Run,
                E::Parry,
                E::Stagger,
                E::Respawn,
                E::Projectile,
                E::ProjectileBounce,
                E::Strike,
                E::Beat,
            ]
            .map(Slot::Event),
        );
        later.push(Slot::WallSlide);
        let drums = [
            score::Voice::LowDrum,
            score::Voice::HighDrum,
            score::Voice::Anvil(0),
            score::Voice::Anvil(1),
        ];
        later.extend(drums.map(Slot::Voice));
        //? Her floor's piece, then everyone's in floor order, then what is heard rarely.
        let first = floor.map_or(0, piece_of);
        let order = std::iter::once(first).chain((0..pieces.len()).filter(|&p| p != first));
        for (n, p) in order.enumerate() {
            later.push(Slot::Drone(p));
            later.extend((0..pieces[p].bells.len()).map(|i| Slot::Bell(p, i)));
            later.extend(score::voices_of(pieces[p]).into_iter().map(Slot::Voice));
            if n == 0 {
                later.extend(
                    [
                        E::Fling,
                        E::Splash,
                        E::Wings,
                        E::Leather,
                        E::Squeak,
                        E::Turned,
                    ]
                    .map(Slot::Event),
                );
                later.extend([E::Hammer, E::Toll, E::Crack].map(Slot::Event));
            }
        }
        later.extend([E::GreatBell, E::Boom].map(Slot::Event));
        later.extend([Slot::Start, Slot::Music]);
        later.extend(
            [
                UiAudioEvent::Hover,
                UiAudioEvent::Click,
                UiAudioEvent::TabChange,
                UiAudioEvent::CheckboxOn,
                UiAudioEvent::CheckboxOff,
            ]
            .map(Slot::Ui),
        );
        //* Each once: a sound made already is skipped.
        let mut seen = Vec::new();
        later.retain(|s| {
            let fresh = !seen.contains(s);
            seen.push(*s);
            fresh
        });
        for slot in now {
            if let Some(s) = me.sound(slot) {
                s.finish();
            }
        }
        me.later = later.into();
        me.tune = overture;
        me
    }

    //? Every sound as something to make: the score's and the longest foley are filled in
    //? by `load` or `boot`.
    fn unmade() -> Self {
        Self {
            start_audio: Sound::whole(render_menu_loop),
            bg_music: Sound::whole(render_gameplay_loop),
            ambient_audio: Sound::whole(|| {
                ogg(include_bytes!("../assets/audio/ambient_audio.ogg"))
            }),

            ui_hover: Sound::whole(|| render_ui_sound(ui_hover_spec())),
            ui_click: Sound::whole(|| render_ui_sound(ui_click_spec())),
            ui_tab_change: Sound::whole(|| render_ui_sound(ui_tab_change_spec())),
            ui_checkbox_on: Sound::whole(|| render_ui_sound(ui_checkbox_on_spec())),
            ui_checkbox_off: Sound::whole(|| render_ui_sound(ui_checkbox_off_spec())),

            sfx_jump: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_jump.ogg"))),
            sfx_land: Sound::whole(|| rendered(foley::land())),
            sfx_dash: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_dash.ogg"))),
            sfx_run: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_run.ogg"))),
            sfx_wall_grab: Sound::whole(|| rendered(foley::wall_grab())),
            sfx_wall_slide: Sound::whole(|| rendered(foley::wall_slide())),

            sfx_swing: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_swing.ogg"))),
            sfx_hit: Sound::whole(|| rendered(foley::hit())),
            sfx_parry: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_parry.ogg"))),
            sfx_stagger: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_stagger.ogg"))),
            sfx_death: Sound::whole(|| render_sfx_sound(sfx_death_spec())),
            sfx_respawn: Sound::whole(|| ogg(include_bytes!("../assets/audio/sfx_respawn.ogg"))),

            sfx_fling: Sound::whole(|| rendered(foley::fling())),
            sfx_splash: Sound::whole(|| rendered(foley::splash())),
            sfx_wings: Sound::whole(|| rendered(foley::wings())),
            sfx_leather: Sound::whole(|| rendered(foley::leather())),
            sfx_squeak: Sound::whole(|| rendered(foley::squeak())),
            sfx_turned: Sound::whole(|| rendered(foley::turned())),
            sfx_hammer: Sound::whole(|| rendered(foley::hammer())),
            sfx_toll: Sound::whole(|| rendered(foley::toll())),
            sfx_great_bell: Sound::made(None),
            sfx_crack: Sound::whole(|| rendered(foley::crack())),
            sfx_boom: Sound::made(None),
            sfx_grapple_static: Sound::whole(|| rendered(foley::grapple_anchor())),
            sfx_grapple_enemy: Sound::whole(|| rendered(foley::grapple_worker())),

            sfx_projectile: Sound::whole(|| {
                ogg(include_bytes!("../assets/audio/sfx_projectile.ogg"))
            }),
            sfx_projectile_bounce: Sound::whole(|| {
                ogg(include_bytes!("../assets/audio/sfx_projectile_bounce.ogg"))
            }),
            bell_notes: Vec::new(),
            drones: Vec::new(),
            piece: 0,
            score_voices: Default::default(),
            sfx_strike: Sound::whole(|| sound_data_from_mono_samples(BELL_RATE, &strike_samples())),
            sfx_beat: Sound::whole(|| sound_data_from_mono_samples(BELL_RATE, &beat_samples())),
            later: Default::default(),
            tune: Vec::new(),
        }
    }

    fn sound(&mut self, slot: Slot) -> Option<&mut Sound> {
        use AudioEvent as E;
        Some(match slot {
            Slot::Ambient => &mut self.ambient_audio,
            Slot::Start => &mut self.start_audio,
            Slot::Music => &mut self.bg_music,
            Slot::WallSlide => &mut self.sfx_wall_slide,
            Slot::Bell(p, i) => self.bell_notes.get_mut(p)?.get_mut(i)?,
            Slot::Drone(p) => self.drones.get_mut(p)?,
            Slot::Voice(v) => self.score_voices.get_mut(&v)?,
            Slot::Ui(e) => match e {
                UiAudioEvent::Hover => &mut self.ui_hover,
                UiAudioEvent::Click => &mut self.ui_click,
                UiAudioEvent::TabChange => &mut self.ui_tab_change,
                UiAudioEvent::CheckboxOn => &mut self.ui_checkbox_on,
                UiAudioEvent::CheckboxOff => &mut self.ui_checkbox_off,
            },
            Slot::Event(e) => match e {
                E::Jump => &mut self.sfx_jump,
                E::Land => &mut self.sfx_land,
                E::Dash => &mut self.sfx_dash,
                E::Run => &mut self.sfx_run,
                E::WallGrab => &mut self.sfx_wall_grab,
                E::Swing => &mut self.sfx_swing,
                E::Hit => &mut self.sfx_hit,
                E::Parry => &mut self.sfx_parry,
                E::Stagger => &mut self.sfx_stagger,
                E::Death => &mut self.sfx_death,
                E::Respawn => &mut self.sfx_respawn,
                E::GrappleStatic => &mut self.sfx_grapple_static,
                E::GrappleEnemy => &mut self.sfx_grapple_enemy,
                E::Projectile => &mut self.sfx_projectile,
                E::ProjectileBounce => &mut self.sfx_projectile_bounce,
                E::Fling => &mut self.sfx_fling,
                E::Splash => &mut self.sfx_splash,
                E::Wings => &mut self.sfx_wings,
                E::Leather => &mut self.sfx_leather,
                E::Squeak => &mut self.sfx_squeak,
                E::Turned => &mut self.sfx_turned,
                E::Hammer => &mut self.sfx_hammer,
                E::Toll => &mut self.sfx_toll,
                E::GreatBell => &mut self.sfx_great_bell,
                E::Crack => &mut self.sfx_crack,
                E::Boom => &mut self.sfx_boom,
                E::Strike => &mut self.sfx_strike,
                E::Beat => &mut self.sfx_beat,
                E::ParryNote(n) => self.bell_notes.get_mut(self.piece)?.get_mut(n as usize)?,
                E::MenuNote(n) => self.bell_notes.first_mut()?.get_mut(n as usize)?,
                E::RunStop => return None,
            },
        })
    }

    //? Make what is still to be made until `until`. Whether anything is left.
    pub fn work(&mut self, until: instant::Instant) -> bool {
        let mut first = true;
        while let Some(&slot) = self.later.front() {
            if !first && instant::Instant::now() >= until {
                return true;
            }
            first = false;
            if self.sound(slot).is_none_or(Sound::step) {
                self.later.pop_front();
            }
        }
        false
    }

    //? A floor's piece is coming: its sounds next.
    pub fn want_piece(&mut self, piece: usize) {
        let voices = score::voices_of(score::pieces()[piece]);
        let mine = |s: &Slot| match *s {
            Slot::Drone(p) | Slot::Bell(p, _) => p == piece,
            Slot::Voice(v) => voices.contains(&v),
            _ => false,
        };
        //* Still behind the title's tune, which may be playing.
        let tune = &self.tune;
        let (tune, rest): (Vec<Slot>, Vec<Slot>) =
            self.later.drain(..).partition(|s| tune_slot(tune, s));
        let (mine, rest): (Vec<Slot>, Vec<Slot>) = rest.into_iter().partition(mine);
        self.later = tune.into_iter().chain(mine).chain(rest).collect();
    }

    //? Whether every sound is made.
    pub fn all_made(&self) -> bool {
        self.later.is_empty()
    }

    //? Whether the title's tune and bells come next: the splash ends in them.
    pub fn tune_next(&self) -> bool {
        self.later.front().is_some_and(|s| tune_slot(&self.tune, s))
    }

    fn play(&mut self, slot: Slot, audio: &mut AudioManager, track: AudioTrack) {
        if let Some(sound) = self.sound(slot).and_then(Sound::get) {
            audio.play_oneshot(sound, track);
        }
    }

    //? Dispatch a game-specific `AudioEvent` to the appropriate sound data.
    pub fn dispatch(&mut self, event: AudioEvent, audio: &mut AudioManager) {
        match event {
            AudioEvent::Run => {
                log::debug!("running sound on");
                if let Some(data) = self.sfx_run.get() {
                    audio.play_loop_sfx(data);
                }
            }
            AudioEvent::RunStop => {
                log::debug!("running sound off");
                audio.stop_loop_sfx(0.1);
            }
            AudioEvent::MenuNote(_) => {
                if let Some(sound) = self.sound(Slot::Event(event)).and_then(Sound::get) {
                    audio.play_oneshot_at(sound, AudioTrack::Ui, 0.4, 0.0);
                }
            }
            _ => self.play(Slot::Event(event), audio, AudioTrack::Sfx),
        }
    }

    //? Her hand on the wall, for as long as she slides.
    pub fn wall_slide(&mut self, sliding: bool, audio: &mut AudioManager) {
        log::debug!("wall slide {sliding}");
        if !sliding {
            audio.stop_loop_sfx(0.12);
        } else if let Some(data) = self.sfx_wall_slide.get() {
            audio.play_loop_sfx(data);
        }
    }

    pub fn play_note(&mut self, note: score::Note, audio: &mut AudioManager) {
        if let Some(sound) = self.score_voices.get_mut(&note.voice).and_then(Sound::get) {
            audio.play_oneshot_at(sound, AudioTrack::Music, f64::from(note.gain), note.pan);
        }
    }

    //? Dispatch an engine-level `UiAudioEvent` to the appropriate UI sound.
    pub fn dispatch_ui(&mut self, event: UiAudioEvent, audio: &mut AudioManager) {
        self.play(Slot::Ui(event), audio, AudioTrack::Ui);
    }
}

//? Whether a sound is the title's: its tune, or the bells its menu rings.
fn tune_slot(tune: &[score::Voice], slot: &Slot) -> bool {
    match slot {
        Slot::Voice(v) => tune.contains(v),
        Slot::Bell(piece, _) => *piece == 0,
        _ => false,
    }
}

//? Which of the score's pieces a floor plays.
fn piece_of(floor: usize) -> usize {
    let piece = score::piece(Some(floor));
    score::pieces()
        .iter()
        .position(|p| std::ptr::eq(*p, piece))
        .unwrap_or(0)
}

struct MenuPatchSlot {
    voice: PatchVoice,
    gain: f32,
}

fn render_menu_loop() -> Option<StaticSoundData> {
    const BASS_NOTES: [f32; 8] = [55.0, 65.41, 73.42, 82.41, 98.0, 110.0, 130.81, 146.83];
    const LEAD_NOTES: [f32; 8] = [
        440.0, 523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66,
    ];
    const CHORD_ROOTS: [f32; 4] = [110.0, 98.0, 130.81, 146.83];
    const BASS_MATRIX: [[u8; 8]; 8] = [
        [0, 35, 10, 0, 20, 5, 0, 0],
        [20, 0, 30, 10, 5, 0, 0, 0],
        [5, 20, 0, 35, 10, 0, 0, 0],
        [10, 5, 25, 0, 30, 5, 0, 0],
        [15, 5, 5, 15, 0, 25, 5, 0],
        [20, 0, 5, 5, 20, 0, 20, 0],
        [5, 15, 0, 0, 10, 25, 0, 15],
        [10, 5, 15, 0, 5, 10, 25, 0],
    ];
    const LEAD_MATRIX: [[u8; 8]; 8] = [
        [0, 32, 12, 4, 0, 0, 0, 4],
        [18, 0, 34, 12, 6, 0, 0, 0],
        [4, 18, 0, 34, 14, 0, 0, 0],
        [4, 4, 20, 0, 30, 10, 0, 0],
        [0, 4, 4, 20, 0, 34, 12, 0],
        [0, 0, 4, 4, 20, 0, 34, 12],
        [4, 0, 0, 4, 4, 24, 0, 28],
        [12, 4, 0, 0, 4, 12, 28, 0],
    ];

    let mut transport = Transport::new(MENU_SAMPLE_RATE, MENU_BPM);
    let loop_samples = (transport.samples_per_step() * MENU_STEPS as f64 + 0.5).max(1.0) as usize;
    let tail_samples = (MENU_TAIL_MS * MENU_SAMPLE_RATE as f32 / 1000.0) as usize;
    let total_samples = loop_samples + tail_samples;

    let kick_pattern = EuclideanPattern::<16>::new(4, 16, 0);
    let snare_pattern = EuclideanPattern::<16>::new(2, 16, 4);
    let hat_pattern = EuclideanPattern::<16>::new(8, 16, 2);
    let bass_pattern = EuclideanPattern::<16>::new(7, 16, 0);
    let lead_pattern = EuclideanPattern::<16>::new(5, 16, 3);
    let shimmer_pattern = EuclideanPattern::<16>::new(3, 16, 7);

    let mut lfsr = Lfsr::new(0xC0DE);
    let mut bass_chain = MarkovChain::<8>::new(BASS_MATRIX, 0);
    let mut lead_chain = MarkovChain::<8>::new(LEAD_MATRIX, 3);
    let mut patch_cursor = 0usize;
    let mut sound_cursor = 0usize;
    let mut patch_voices: [MenuPatchSlot; MENU_PATCH_VOICES] =
        core::array::from_fn(|_| MenuPatchSlot {
            voice: PatchVoice::new(MENU_SAMPLE_RATE),
            gain: 0.0,
        });
    let mut sound_voices: [SoundVoice; MENU_SOUND_VOICES] =
        core::array::from_fn(|_| SoundVoice::new(MENU_SAMPLE_RATE));
    let mut mix = vec![0.0f32; total_samples];

    for (sample_index, mixed_sample) in mix.iter_mut().enumerate() {
        if sample_index < loop_samples && transport.tick() {
            let step = (transport.current_step() % MENU_STEPS as u64) as usize;
            let step16 = step % 16;

            if kick_pattern.is_active(step16) {
                trigger_menu_patch(
                    &mut patch_voices,
                    &mut patch_cursor,
                    Patch::Kick,
                    if step16 == 0 { 0.72 } else { 0.58 },
                );
            }
            if snare_pattern.is_active(step16) {
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::Snare, 0.46);
            }
            if hat_pattern.is_active(step16) && step16 != 0 && step16 != 8 {
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::HiHat, 0.24);
            }
            if step.is_multiple_of(16) {
                let root = CHORD_ROOTS[(step / 16) % CHORD_ROOTS.len()];
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_chord_spec(root, 0.42),
                );
            }
            if bass_pattern.is_active(step16) {
                let note = BASS_NOTES[bass_chain.next(lfsr.next_u16())];
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_bass_spec(note, 0.72),
                );
            }
            if lead_pattern.is_active(step16) && step >= 16 {
                let note = LEAD_NOTES[lead_chain.next(lfsr.next_u16())];
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_lead_spec(note, 0.38),
                );
            }
            if shimmer_pattern.is_active(step16) && step >= 32 {
                let note = LEAD_NOTES[lead_chain.next(lfsr.next_u16())] * 2.0;
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_shimmer_spec(note, 0.18),
                );
            }
        }

        let mut sample = 0.0f32;
        for slot in &mut patch_voices {
            sample += slot.voice.next_sample() as f32 / 32768.0 * slot.gain;
        }
        for voice in &mut sound_voices {
            sample += voice.next_sample() as f32 / 32768.0;
        }
        *mixed_sample = soft_clip(sample * 0.62);
    }

    for i in 0..tail_samples {
        mix[i] = soft_clip(mix[i] + mix[loop_samples + i]);
    }

    let samples: Vec<i16> = mix[..loop_samples]
        .iter()
        .map(|sample| sample_to_i16(*sample * 0.86))
        .collect();
    sound_data_from_mono_samples(MENU_SAMPLE_RATE, &samples)
}

fn render_gameplay_loop() -> Option<StaticSoundData> {
    const BASS_NOTES: [f32; 8] = [49.0, 55.0, 65.41, 73.42, 82.41, 98.0, 110.0, 130.81];
    const LEAD_NOTES: [f32; 8] = [392.0, 440.0, 523.25, 587.33, 659.25, 783.99, 880.0, 1046.5];
    const CHORD_ROOTS: [f32; 8] = [98.0, 110.0, 82.41, 73.42, 98.0, 130.81, 82.41, 110.0];
    const BASS_MATRIX: [[u8; 8]; 8] = [
        [0, 34, 8, 0, 22, 8, 0, 0],
        [24, 0, 28, 6, 12, 0, 0, 0],
        [6, 18, 0, 34, 14, 0, 0, 0],
        [10, 4, 22, 0, 32, 8, 0, 0],
        [18, 6, 4, 16, 0, 28, 6, 0],
        [22, 0, 4, 8, 20, 0, 22, 0],
        [8, 10, 0, 0, 12, 26, 0, 18],
        [14, 4, 12, 0, 6, 12, 28, 0],
    ];
    const LEAD_MATRIX: [[u8; 8]; 8] = [
        [0, 30, 10, 0, 12, 0, 0, 0],
        [16, 0, 30, 10, 0, 6, 0, 0],
        [4, 16, 0, 32, 12, 0, 0, 0],
        [0, 6, 18, 0, 30, 14, 0, 0],
        [0, 0, 8, 18, 0, 30, 12, 0],
        [0, 0, 0, 6, 20, 0, 32, 14],
        [8, 0, 0, 0, 6, 22, 0, 26],
        [24, 8, 0, 0, 0, 10, 18, 0],
    ];

    let mut transport = Transport::new(GAME_SAMPLE_RATE, GAME_BPM);
    let loop_samples = (transport.samples_per_step() * GAME_STEPS as f64 + 0.5).max(1.0) as usize;
    let tail_samples = (GAME_TAIL_MS * GAME_SAMPLE_RATE as f32 / 1000.0) as usize;
    let total_samples = loop_samples + tail_samples;

    let hat_pattern = EuclideanPattern::<16>::new(11, 16, 2);
    let bass_pattern = EuclideanPattern::<16>::new(9, 16, 0);
    let pulse_pattern = EuclideanPattern::<16>::new(5, 16, 1);
    let lead_pattern = EuclideanPattern::<16>::new(3, 16, 6);
    let shimmer_pattern = EuclideanPattern::<16>::new(2, 16, 11);

    let mut lfsr = Lfsr::new(0xA11C);
    let mut bass_chain = MarkovChain::<8>::new(BASS_MATRIX, 0);
    let mut lead_chain = MarkovChain::<8>::new(LEAD_MATRIX, 2);
    let mut patch_cursor = 0usize;
    let mut sound_cursor = 0usize;
    let mut patch_voices: [MenuPatchSlot; GAME_PATCH_VOICES] =
        core::array::from_fn(|_| MenuPatchSlot {
            voice: PatchVoice::new(GAME_SAMPLE_RATE),
            gain: 0.0,
        });
    let mut sound_voices: [SoundVoice; GAME_SOUND_VOICES] =
        core::array::from_fn(|_| SoundVoice::new(GAME_SAMPLE_RATE));
    let mut mix = vec![0.0f32; total_samples];

    for (sample_index, mixed_sample) in mix.iter_mut().enumerate() {
        if sample_index < loop_samples && transport.tick() {
            let step = (transport.current_step() % GAME_STEPS as u64) as usize;
            let step16 = step % 16;
            let phrase = step / 16;
            let root = CHORD_ROOTS[phrase % CHORD_ROOTS.len()];

            if matches!(step16, 0 | 8) {
                let kick_gain = if step16 == 0 { 0.68 } else { 0.50 };
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::Kick, kick_gain);
            }
            if matches!(step16, 4 | 12) {
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::Snare, 0.34);
            }
            if hat_pattern.is_active(step16) && !matches!(step16, 0 | 4 | 8 | 12) {
                let hat_gain = if phrase >= 4 { 0.19 } else { 0.16 };
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::HiHat, hat_gain);
            }
            if matches!(step % 64, 30 | 62) {
                trigger_menu_patch(&mut patch_voices, &mut patch_cursor, Patch::HiHat, 0.12);
            }
            if step.is_multiple_of(16) {
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_chord_spec(root, 0.30),
                );
            }
            if pulse_pattern.is_active(step16) {
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    gameplay_pulse_spec(root * 2.0, 0.24),
                );
            }
            if bass_pattern.is_active(step16) {
                let note = BASS_NOTES[bass_chain.next(lfsr.next_u16())];
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_bass_spec(note, 0.64),
                );
            }
            if lead_pattern.is_active(step16) && step >= 32 && !phrase.is_multiple_of(4) {
                let note = LEAD_NOTES[lead_chain.next(lfsr.next_u16())];
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    gameplay_accent_spec(note, 0.20),
                );
            }
            if shimmer_pattern.is_active(step16) && step >= 64 {
                let note = LEAD_NOTES[lead_chain.next(lfsr.next_u16())] * 2.0;
                trigger_menu_sound(
                    &mut sound_voices,
                    &mut sound_cursor,
                    menu_shimmer_spec(note, 0.10),
                );
            }
        }

        let mut sample = 0.0f32;
        for slot in &mut patch_voices {
            sample += slot.voice.next_sample() as f32 / 32768.0 * slot.gain;
        }
        for voice in &mut sound_voices {
            sample += voice.next_sample() as f32 / 32768.0;
        }
        *mixed_sample = soft_clip(sample * 0.54);
    }

    for i in 0..tail_samples {
        mix[i] = soft_clip(mix[i] + mix[loop_samples + i]);
    }

    let samples: Vec<i16> = mix[..loop_samples]
        .iter()
        .map(|sample| sample_to_i16(*sample * 0.88))
        .collect();
    sound_data_from_mono_samples(GAME_SAMPLE_RATE, &samples)
}

fn trigger_menu_patch(voices: &mut [MenuPatchSlot], cursor: &mut usize, patch: Patch, gain: f32) {
    let start = *cursor;
    for offset in 0..voices.len() {
        let index = (start + offset) % voices.len();
        if !voices[index].voice.is_active() {
            voices[index].voice.trigger(patch);
            voices[index].gain = gain;
            *cursor = (index + 1) % voices.len();
            return;
        }
    }

    voices[*cursor].voice.trigger(patch);
    voices[*cursor].gain = gain;
    *cursor = (*cursor + 1) % voices.len();
}

fn trigger_menu_sound(voices: &mut [SoundVoice], cursor: &mut usize, spec: SoundSpec) {
    let start = *cursor;
    for offset in 0..voices.len() {
        let index = (start + offset) % voices.len();
        if !voices[index].is_active() {
            voices[index].trigger(spec);
            *cursor = (index + 1) % voices.len();
            return;
        }
    }

    voices[*cursor].trigger(spec);
    *cursor = (*cursor + 1) % voices.len();
}

fn menu_bass_spec(freq: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        360.0,
        3,
        [
            Layer::tone(
                Waveform::Sawtooth,
                gain * 0.34,
                330.0,
                freq,
                freq * 0.995,
                Curve::Hold,
                Curve::Decay,
            )
            .filtered(FilterMode::LowPass, 0.035),
            Layer::tone(
                Waveform::Square,
                gain * 0.14,
                240.0,
                freq * 0.5,
                freq * 0.5,
                Curve::Hold,
                Curve::Decay,
            )
            .filtered(FilterMode::LowPass, 0.028),
            Layer::tone(
                Waveform::Sine,
                gain * 0.32,
                320.0,
                freq,
                freq,
                Curve::Hold,
                Curve::Decay,
            ),
            Layer::silent(),
        ],
    )
}

fn menu_chord_spec(root: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        1180.0,
        4,
        [
            Layer::tone(
                Waveform::Sawtooth,
                gain * 0.12,
                1120.0,
                root,
                root * 1.002,
                Curve::Hold,
                Curve::Linear,
            )
            .filtered(FilterMode::LowPass, 0.018),
            Layer::tone(
                Waveform::Triangle,
                gain * 0.10,
                1080.0,
                root * 1.5,
                root * 1.502,
                Curve::Hold,
                Curve::Linear,
            )
            .filtered(FilterMode::LowPass, 0.014),
            Layer::tone(
                Waveform::Square,
                gain * 0.055,
                900.0,
                root * 2.0,
                root * 2.0,
                Curve::Hold,
                Curve::Linear,
            )
            .filtered(FilterMode::LowPass, 0.012),
            Layer::noise(0.018, 700.0, Curve::Linear, FilterMode::LowPass, 0.006).starting_at(90.0),
        ],
    )
}

fn menu_lead_spec(freq: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        220.0,
        3,
        [
            Layer::tone(
                Waveform::Triangle,
                gain * 0.30,
                200.0,
                freq,
                freq * 1.002,
                Curve::Hold,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Sawtooth,
                gain * 0.12,
                160.0,
                freq * 2.0,
                freq * 2.0,
                Curve::Hold,
                Curve::Decay,
            )
            .filtered(FilterMode::HighPass, 0.03),
            Layer::noise(0.018, 34.0, Curve::Linear, FilterMode::HighPass, 0.08),
            Layer::silent(),
        ],
    )
}

fn gameplay_pulse_spec(freq: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        180.0,
        3,
        [
            Layer::tone(
                Waveform::Sawtooth,
                gain * 0.20,
                160.0,
                freq,
                freq * 0.998,
                Curve::Hold,
                Curve::Decay,
            )
            .filtered(FilterMode::LowPass, 0.035),
            Layer::tone(
                Waveform::Square,
                gain * 0.08,
                120.0,
                freq * 0.5,
                freq * 0.5,
                Curve::Hold,
                Curve::Decay,
            )
            .filtered(FilterMode::LowPass, 0.026),
            Layer::noise(0.010, 32.0, Curve::Linear, FilterMode::HighPass, 0.09).starting_at(8.0),
            Layer::silent(),
        ],
    )
}

fn gameplay_accent_spec(freq: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        190.0,
        3,
        [
            Layer::tone(
                Waveform::Triangle,
                gain * 0.22,
                170.0,
                freq,
                freq * 1.002,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Sine,
                gain * 0.12,
                140.0,
                freq * 1.5,
                freq * 1.5,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(22.0),
            Layer::noise(0.010, 24.0, Curve::Linear, FilterMode::HighPass, 0.08),
            Layer::silent(),
        ],
    )
}

fn menu_shimmer_spec(freq: f32, gain: f32) -> SoundSpec {
    SoundSpec::from_layers(
        360.0,
        2,
        [
            Layer::tone(
                Waveform::Sine,
                gain * 0.22,
                320.0,
                freq,
                freq * 0.5,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Triangle,
                gain * 0.18,
                260.0,
                freq * 1.5,
                freq,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(12.0),
            Layer::silent(),
            Layer::silent(),
        ],
    )
}

fn soft_clip(sample: f32) -> f32 {
    sample / (1.0 + sample.abs())
}

fn sample_to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
}

fn sfx_death_spec() -> SoundSpec {
    SoundSpec::from_layers(
        620.0,
        4,
        [
            Layer::tone(
                Waveform::Sine,
                0.42,
                560.0,
                196.0,
                41.2,
                Curve::Decay,
                Curve::Linear,
            ),
            Layer::tone(
                Waveform::Sawtooth,
                0.18,
                420.0,
                392.0,
                73.42,
                Curve::Decay,
                Curve::Linear,
            )
            .filtered(FilterMode::LowPass, 0.026),
            Layer::noise(0.13, 120.0, Curve::Decay, FilterMode::LowPass, 0.075),
            Layer::tone(
                Waveform::Triangle,
                0.16,
                260.0,
                1174.66,
                220.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(70.0),
        ],
    )
}

fn rendered(frames: Vec<score::Frame>) -> Option<StaticSoundData> {
    sound_data_from_stereo_frames(score::RATE, &frames)
}

fn render_ui_sound(spec: SoundSpec) -> Option<StaticSoundData> {
    render_sound_spec(spec, UI_SAMPLE_RATE)
}

fn render_sfx_sound(spec: SoundSpec) -> Option<StaticSoundData> {
    render_sound_spec(spec, UI_SAMPLE_RATE)
}

fn render_sound_spec(spec: SoundSpec, sample_rate: u32) -> Option<StaticSoundData> {
    let sample_count = ((spec.duration_ms * sample_rate as f32) / 1000.0)
        .ceil()
        .max(1.0) as usize;
    let mut voice = SoundVoice::new(sample_rate);
    let mut samples = Vec::with_capacity(sample_count);

    voice.trigger(spec);
    for i in 0..sample_count {
        let fade = edge_fade(i, sample_count, 64);
        samples.push((voice.next_sample() as f32 * fade) as i16);
    }

    sound_data_from_mono_samples(sample_rate, &samples)
}

fn edge_fade(index: usize, len: usize, fade_samples: usize) -> f32 {
    let fade_in = if fade_samples == 0 {
        1.0
    } else {
        (index as f32 / fade_samples as f32).clamp(0.0, 1.0)
    };
    let remaining = len.saturating_sub(index + 1);
    let fade_out = if fade_samples == 0 {
        1.0
    } else {
        (remaining as f32 / fade_samples as f32).clamp(0.0, 1.0)
    };

    fade_in.min(fade_out)
}

fn ui_hover_spec() -> SoundSpec {
    SoundSpec::from_layers(
        46.0,
        2,
        [
            Layer::tone(
                Waveform::Sine,
                0.16,
                42.0,
                1320.0,
                1760.0,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Triangle,
                0.08,
                32.0,
                2640.0,
                2200.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(5.0),
            Layer::silent(),
            Layer::silent(),
        ],
    )
}

fn ui_click_spec() -> SoundSpec {
    SoundSpec::from_layers(
        74.0,
        3,
        [
            Layer::tone(
                Waveform::Triangle,
                0.24,
                62.0,
                760.0,
                420.0,
                Curve::Decay,
                Curve::Decay,
            ),
            Layer::noise(0.10, 16.0, Curve::Linear, FilterMode::HighPass, 0.08),
            Layer::tone(
                Waveform::Sine,
                0.08,
                45.0,
                1500.0,
                900.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(9.0),
            Layer::silent(),
        ],
    )
}

fn ui_tab_change_spec() -> SoundSpec {
    SoundSpec::from_layers(
        118.0,
        3,
        [
            Layer::tone(
                Waveform::Sine,
                0.18,
                58.0,
                740.0,
                980.0,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Triangle,
                0.14,
                70.0,
                1110.0,
                1480.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(34.0),
            Layer::noise(0.035, 24.0, Curve::Linear, FilterMode::HighPass, 0.04).starting_at(6.0),
            Layer::silent(),
        ],
    )
}

fn ui_checkbox_on_spec() -> SoundSpec {
    SoundSpec::from_layers(
        96.0,
        3,
        [
            Layer::tone(
                Waveform::Triangle,
                0.20,
                82.0,
                520.0,
                1040.0,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Sine,
                0.10,
                54.0,
                1560.0,
                2080.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(18.0),
            Layer::noise(0.025, 18.0, Curve::Linear, FilterMode::HighPass, 0.07),
            Layer::silent(),
        ],
    )
}

fn ui_checkbox_off_spec() -> SoundSpec {
    SoundSpec::from_layers(
        92.0,
        3,
        [
            Layer::tone(
                Waveform::Triangle,
                0.18,
                76.0,
                740.0,
                360.0,
                Curve::Linear,
                Curve::Decay,
            ),
            Layer::tone(
                Waveform::Sine,
                0.08,
                48.0,
                520.0,
                390.0,
                Curve::Linear,
                Curve::Decay,
            )
            .starting_at(14.0),
            Layer::noise(0.035, 22.0, Curve::Linear, FilterMode::LowPass, 0.10),
            Layer::silent(),
        ],
    )
}

// ---------------------------------------------------------------------------
// Bells, the hammer and the beat (Strike A Note, step 5)
// ---------------------------------------------------------------------------

const BELL_RATE: u32 = 44_100;

fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 8_388_608.0 - 1.0
}

//? Scale to a peak and convert to 16-bit, with a short fade-in against clicks.
fn finish(mut out: Vec<f32>, peak: f32) -> Vec<i16> {
    let max = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    let fade = (BELL_RATE as f32 * 0.002) as usize;
    for (i, s) in out.iter_mut().enumerate() {
        let ramp = if i < fade {
            i as f32 / fade as f32
        } else {
            1.0
        };
        *s = *s / max * peak * ramp;
    }
    out.iter().map(|s| (s * 32767.0) as i16).collect()
}

//? The Ringer's hammer on bronze: inharmonic metal partials and a noise burst, short.
fn strike_samples() -> Vec<i16> {
    let n = (0.35 * BELL_RATE as f32) as usize;
    let mut out = vec![0.0f32; n];
    for (f, amp, decay) in [
        (620.0, 0.5, 0.12),
        (1027.0, 0.4, 0.09),
        (1630.0, 0.3, 0.06),
        (2310.0, 0.2, 0.04),
    ] {
        let w = std::f32::consts::TAU * f / BELL_RATE as f32;
        let k = (-1.0 / (decay * BELL_RATE as f32)).exp();
        let mut env = amp;
        for (i, s) in out.iter_mut().enumerate() {
            *s += env * (w * i as f32).sin();
            env *= k;
        }
    }
    let mut seed = 0xc1a2_u32;
    let burst = (BELL_RATE as f32 * 0.012) as usize;
    for (i, s) in out.iter_mut().take(burst).enumerate() {
        *s += noise(&mut seed) * 0.6 * (1.0 - i as f32 / burst as f32);
    }
    finish(out, 0.45)
}

//? A distant drop hammer: a low thud falling in pitch, with a soft knock.
fn beat_samples() -> Vec<i16> {
    let n = (0.4 * BELL_RATE as f32) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut seed = 0xbea7_u32;
    let mut low = 0.0f32;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f32 / BELL_RATE as f32;
        let f = 48.0 + 70.0 * (-t / 0.05).exp();
        phase += std::f32::consts::TAU * f / BELL_RATE as f32;
        let body = phase.sin() * (-t / 0.16).exp();
        //? The knock: noise through a gentle low-pass.
        low += (noise(&mut seed) - low) * 0.08;
        let knock = low * (-t / 0.02).exp() * 1.5;
        *s = body + knock;
    }
    finish(out, 0.38)
}

#[cfg(test)]
mod bell_tests {
    use super::*;

    #[test]
    fn strike_and_beat_are_short_and_loud_enough() {
        for s in [strike_samples(), beat_samples()] {
            assert!(s.len() < BELL_RATE as usize);
            assert!(s.iter().any(|v| v.unsigned_abs() > 8000));
        }
    }
}
