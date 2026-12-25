//! Sound recordings are decoded only on the bank workers. Keep material-specific
//! transients and distance cues under the new foley, never on the audio callback.
use crate::{dsp::{looped,S},sfx::Sfx};
macro_rules! pcm { ($key:literal) => {
    include_bytes!(concat!("../media/b16/", $key, ".pcm")).as_slice()
} }
macro_rules! take { ($key:literal) => {
    include_bytes!(concat!("../media/b17/", $key, ".pcm")).as_slice()
} }

// Short steps keep the same transient at every speed. Vary the shoe strike
// with small pitch and brightness changes across successive contacts.
fn footstep(data: &[u8], variant: usize) -> S {
    let sample = decode(data);
    let rate = [1.0,0.94,1.08,0.98,1.04,0.91][variant % 6];
    let n = ((sample.0.len()-1) as f32 / rate) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let pos = i as f32 * rate;
        let j = pos as usize;
        out.push(sample.0[j] + (sample.0[j+1]-sample.0[j])*pos.fract());
    }
    S(out).hp(55.).lp(if variant%2 == 0 {14500.} else {8500.}).finish(0.04)
}
fn decode(data:&[u8])->S {
    S(data.chunks_exact(2).map(|v|i16::from_le_bytes([v[0],v[1]]) as f32/32768.).collect())
}
pub fn recorded(id:Sfx)->Option<S> { take_for(id,0) }

pub fn take_for(id:Sfx, variant:usize)->Option<S> {
    use Sfx::*;
    Some(match id {
        TransportHorn => decode(take!("horn")).finish(0.15),
        StepGrass => footstep(take!("grass"),variant),
        StepDirt => footstep(take!("dirt"),variant),
        StepSnow => footstep(take!("snow"),variant),
        StepWood => footstep(take!("wood"),variant),
        StepStone => footstep(take!("rock"),variant),
        StepMetal => footstep(take!("metal"),variant),
        Rotor15 => looped(decode(take!("heli")),0.28),
        RadioShoals => decode(pcm!("shoals")),
        RadioNight => decode(pcm!("night")),
        RadioSalvage => decode(pcm!("salvage")),
        LoopLocker => looped(decode(pcm!("find")),0.29),
        Latch15 => decode(pcm!("unlock")),
        LockerOpen => decode(pcm!("open")),
        LoopDrumFire|LoopCampfire|VehicleFire => looped(decode(take!("fire")).hp(95.),0.34),
        LoopCharge => decode(pcm!("drink")),
        Jet15 => decode(pcm!("boost")),
        _=>return None,
    })
}

pub fn layer(id:Sfx,variant:usize,source:S)->S {
    use Sfx::*;
    let name=id.def().name;
    let prefix=|list:&[&str]|list.iter().any(|x|name.starts_with(x));
    if id.def().looped {
        // Retain the original period for synchronized, RPM-driven and location loops.
        let (data,gain)=match id {
            LoopRocket => (pcm!("wind"),0.55),
            LoopWrap|LoopMedkit|LoopHelp => (pcm!("aid"),0.64),
            LoopReel|LoopWinch|LoopReelWheat|LoopCable|LoopRope => (pcm!("reel"),0.48),
            LoopLeak|LoopBoil|LoopHose|LoopVent|LoopFlue => (pcm!("fizz"),0.56),
            LoopPool|LoopRill|LoopSpill => (pcm!("surf"),0.37),
            LoopDiesel|LoopPump|LoopWagon|LoopSaw|LoopSpin => (pcm!("engine"),0.32),
            LoopSkid => (pcm!("wind"),0.35),
            LoopCrop|LoopBrush => (pcm!("wild"),0.45),
            PlaneLow|PlaneHigh|LoopRotor => (take!("plane"),0.85),
            TruckLow|TruckHigh => (take!("truck"),0.68),
            BuggyLow|BuggyHigh => (take!("buggy"),0.66),
            SkiffLow|SkiffHigh => (take!("boat"),0.67),
            LoopWind|LoopRush => (pcm!("wind"),0.52),
            LoopSea|LoopRipple|LoopWash|HullWash|LoopBelow => (pcm!("surf"),0.60),
            LoopSquall|LoopStatic => (pcm!("storm"),0.65),
            LoopTrolley|GearWhine => (pcm!("line"),0.42),
            LoopFlutter|LoopLines|LoopSock|LoopFlag => (pcm!("flutter"),0.50),
            LoopLeaves|LoopInsects => (pcm!("wild"),0.42),
            _ if prefix(&["Bed","LoopMill","LoopWind","LoopDust","LoopMoored"]) => (pcm!("wild"),0.16),
            _=>return source,
        };
        // Leave the sub-160 Hz band clear for the stall warning.
        let sample=match id {
            PlaneLow => decode(data).hp(205.).lp(850.),
            PlaneHigh => decode(data).hp(280.),
            TruckLow|BuggyLow|SkiffLow => decode(data).hp(240.).lp(950.),
            TruckHigh|BuggyHigh|SkiffHigh => decode(data).hp(260.),
            _ => decode(data),
        };
        let mut bed=looped(sample,0.15);
        let n=source.0.len();
        if n<100 {return source}
        if n<bed.0.len() {
            let overlap=(bed.0.len()-n).min(n/3).min(2400);
            bed.0.truncate(n+overlap);
            bed=looped(bed,overlap as f32/48000.);
        }
        let mut mixed=source.norm();
        let repeats=(n as f32/bed.0.len() as f32).round().max(1.) as usize;
        for (i,x) in mixed.0.iter_mut().enumerate() {
            let f=(i*repeats % n) as f32 * bed.0.len() as f32/n as f32;
            let j=f as usize % bed.0.len();
            *x+=gain*(bed.0[j]+(bed.0[(j+1)%bed.0.len()]-bed.0[j])*f.fract());
        }
        return mixed
    }
    let (bytes,weight)=match id {
        StartTruck|StartPlane|StartBuggy|StartSkiff => (pcm!("start"),0.67),
        WeakWood|Trunk => (pcm!("strike"),0.55),
        WeakMetal|TinClank|Steel|Chains|LoosePlate|VehicleRighted => (pcm!("steel"),0.45),
        WeakStone|RollHard|ConeKnock|GrenadeBounce => (pcm!("stone"),0.43),
        VehicleHop|Trampoline|PadThrow|SpringsDown => (pcm!("leap"),0.5),
        EngineStop|EngineStall|RamBody|MoverSettle|WagonStop => (pcm!("crash"),0.32),
        RocketOut|RocketIn|AirPush|PadSet|HookMiss => (pcm!("swing"),0.52),
        RoofGroan|ShipGroan|Rope|WagonStart => (pcm!("creak"),0.58),
        RoofTear|RoofSlab|BoxBoom|StakeFall|PadBreak => (pcm!("collapse"),0.58),
        HookBite|HookOff|RodTaken|MoverEngage|FishHook|Nozzle => (pcm!("rack"),0.35),
        FishBonus|FishShow|WinLine => (pcm!("rare"),0.5),
        FishBite|FishNibble|FishAway|LureTap|LureBack|HoleGurgle|HoleJet|HoldDrip|EmoteDrip => (pcm!("water"),0.35),
        AimOn|AimOff|CrouchDown|CrouchUp|SmallWings|GullWings|PigeonOff|EmotePat|EmoteRope|RollLoose|RodWind => (pcm!("cloth"),0.42),
        SelfDown|MateDown|DownHit|DownDrop|EmoteThump => (pcm!("hit"),0.43),
        FireLight|VehicleIgnite|RingBreak|FuelHoled|FuseTick => (pcm!("spark"),0.48),
        SquallRead|RingClose|ExplosionFar|EchoBoom => (pcm!("squall"),0.36),
        _ if name.ends_with("Bell") || name=="BottleRing" => (pcm!("bell"),0.43),
        _ if prefix(&["Far","Echo","Tail"]) => (pcm!("far"),0.48),
        _ if prefix(&["Eat"]) => (pcm!("crunch"),0.60),
        _ if prefix(&["Horn","MoverHorn","SupplyCall"]) => (pcm!("horn"),0.32),
        _ if prefix(&["RankUp","Recap","RocketLock","VehicleAlarm"]) => (pcm!("confirm"),0.54),
        ShotPump|ShotSpas|ShotDouble => (pcm!("pump"),0.92),
        ShotTac => (pcm!("tac"),0.98),
        ShotLauncher|Explosion|Fireball|ChargeBurst => (pcm!("blast"),0.95),
        Swing|Throw|RodCast => (pcm!("swing"),0.84),
        GliderOpen|GliderSnap => (pcm!("glide"),0.88),
        JumpOff|HatchJump => (pcm!("leap"),0.6),
        HitBody|HitHead|BodyHit|HurtFlesh|ImpactFlesh => (pcm!("hit"),0.85),
        HitShield|HurtShield|ImpactShield|StormZap => (pcm!("spark"),0.75),
        ShieldBroke|ShieldLost|CellBurst => (pcm!("shield"),0.91),
        ElimCue|OtherDown|DownCue => (pcm!("elim"),0.90),
        UiConfirm|UiToggle|ReadyOn|LobbyPlay|Wear => (pcm!("confirm"),0.68),
        UiHover => (pcm!("select"),0.22),
        PickEpic|PickLegendary|Bought|QuestClaim|CacheOpen => (pcm!("rare"),0.80),
        ImpactWood|HarvestWood|DoorKnockWood => (pcm!("strike"),0.72),
        ImpactRock|ImpactBrick|HarvestStone|ChargeStone => (pcm!("stone"),0.78),
        ImpactMetal|HarvestMetal|ChargeMetal => (pcm!("steel"),0.76),
        StormWarn|StormMove|Thunder => (pcm!("squall"),0.8),
        VehicleDoor|DoorStopMetal => (pcm!("door"),0.60),
        CrashLight|CrashHeavy|WreckFall => (pcm!("crash"),0.77),
        GliderClose|Rustle|TyreScrub|TyreSqueal => (pcm!("slide"),0.35),
        _ if prefix(&["Shot","HookShot"]) => (pcm!("shot"),0.55),
        _ if prefix(&["Draw","Mag","Bolt","Dry","Shell","Swap","PumpRack","Load","Spin","Reload","Search","Edit","Case","Casing","RadioKnob"]) => (pcm!("rack"),0.44),
        _ if prefix(&["ImpactWater","StepWater","Swim","Wade","HullSlap","Plunge","Pool","FishLeap","LurePlop","Drip","FireOut"]) => (pcm!("water"),0.58),
        _ if prefix(&["Step","Land","WheelsDown","Crawl","EmoteStamp","DownLand"]) => (pcm!("step"),0.4),
        _ if prefix(&["Break","Broke","Debris","Tree","SupplyThud"]) => (pcm!("collapse"),0.54),
        _ if prefix(&["Place","Door","Open","Build","Shift","LineOn","LineOff"]) => (pcm!("build"),0.47),
        _ if prefix(&["Shield","ConsumeDone","BackUp","UpAgain"]) => (pcm!("heal"),0.65),
        _ if prefix(&["Pick","Reveal","FishCatch","ChartFound","Dropped"]) => (pcm!("loot"),0.58),
        _ if prefix(&["Ui","Disc","Lobby","Map","Ready","SupplyBeep"]) => (pcm!("select"),0.50),
        _ if prefix(&["Impact","Harvest","Dig","Charge","Ball","Pail","SandFall"]) => (pcm!("stone"),0.30),
        _ if prefix(&["Slide","Spin","Glider","EmoteCloth","Feather","Line","Whiz","Bullet","Wing"]) => (pcm!("swing"),0.36),
        _=>return source,
    };
    // Preserve the identifying spectrum of each weapon and the pitch of ranked
    // feedback. Use the recording as the attack on those short cues.
    let shot = prefix(&["Shot","Far","Echo","Tail"]);
    let reward = prefix(&["Pick","Reveal","ConsumeDone"]) ||
        matches!(id,HitBody|HitHead|HitShield|ShieldBroke|ElimCue|UiConfirm);
    let weight = if reward { weight*0.12 } else if shot { weight*0.24 } else { weight };
    let secs=if shot {source.secs().min(0.105)} else if reward {source.secs().min(0.08)} else {source.secs()};
    let cut=if prefix(&["Step","Ui","Hit","Draw","Mag","Shot","Pick","Swim","Dry","Shell","Impact","Swap","Wade"]) {secs.min(0.58)} else {secs};
    let mut layer=decode(&bytes[..bytes.len().min((cut*48000.) as usize*2)]).norm();
    if variant>0 {
        let rate=1.0+0.032*variant as f32;
        for i in 0..(layer.0.len() as f32/rate) as usize {
            layer.0[i]=layer.0[(i as f32*rate) as usize];
        }
        layer.0.truncate((layer.0.len() as f32/rate) as usize);
    }
    let mut out=source.norm();
    out.add(&layer.finish(0.045),weight,0.);
    // Keep the grenade launcher's low thump distinct from rifle and shotgun cracks.
    match id {
        ShotLobber => out.lp(1350.0),
        ShotBattle | FarBattle | TailBattle => out.hp(290.0),
        _ => out,
    }
}
