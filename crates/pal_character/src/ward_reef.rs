//! Four Shoals regulars. The wetsuit, trunks and jersey are cut into the same
//! skinned surface as the body. That keeps their edges sealed throughout a stride.
use super::{face::*, form::*, hair::*, rig::*, sculpt::*, swim, wear::*};
use pal_core::{math::{sdf::su, smoothstep, noise3}, mesh::*, skeleton::J, *};

const INK: Rgb = [25,32,48];
const FOAM: Rgb = [241,241,212];
const GOLD: Rgb = [255,179,35];
const SURF: Rgb = [46,206,192];
const BONE: Rgb = [199,244,221];

pub fn outfit(i:usize)->Kit {
    let mut k=Kit::default();
    let diver=i==12;
    let skull=i==11;
    let beach=i<=10;
    let (skin, hair, trim, main) = match i {
        9 => (rgb(0x965C40), rgb(0x2D2025), GOLD, rgb(0xD63236)),
        10 => (rgb(0xD89469), rgb(0xC3823C), rgb(0xFF6451), rgb(0x1C659B)),
        11 => (INK, INK, SURF, rgb(0x28233D)),
        _ => (rgb(0xBC8058), rgb(0x322535), rgb(0xFF7939), rgb(0x178B97)),
    };
    let f=Form::new(Build{fem:if diver{1.0}else{0.0},bulk:[1.13,0.95,0.88,0.96][i-9],belly:0.0,hand:1.18});
    let hem=if i==9{0.695}else{0.596};
    let field=|p:Vec3|{
        let a=arm_co(ax(p));
        let wrist=if p.x.abs()>0.30{a.x-if beach{0.456}else{0.512}}else{-1.0};
        let loose=if beach && p.y<1.05{
            smoothstep(1.04,0.99,p.y)*smoothstep(hem-0.009,hem+0.011,p.y)*
            (0.009+0.014*smoothstep(0.92,hem,p.y)+0.002*(leg_uv(p).x*99.0+p.y*8.0).sin())
        }else{0.0};
        let chest=su(f.torso(p),f.arm(p),0.043);
        let body=su(chest,f.leg(p),0.034)-loose;
        body.max(wrist).max(p.y-1.529).max(0.084-p.y)
    };
    let m=reduce(&nets(vec3(-0.667,0.062,-0.213),vec3(0.667,1.56,0.208),0.0075,0.0035,&field),5100,&|_|0.24);
    // Cut a band at each of its two boundaries separately. Sampling the
    // absolute distance once misses bands narrower than a triangle.
    let (pants,top)=split(&m,&|p|p.y-1.01);
    let pants=if beach {
        let edge=move|p:Vec3|p.y-hem-0.22*p.x.abs();
        paint_zones(pants,Mat::Knit,INK,&[
            zone(Mat::Fabric,main,|p|p.y-0.974),
            zone(Mat::Fabric,FOAM,move|p|edge(p)-0.106),
            zone(Mat::Fabric,main,move|p|edge(p)-0.091),
            zone(Mat::Fabric,trim,move|p|edge(p)-0.079),
            zone(Mat::Fabric,main,move|p|edge(p)-0.035),
            zone(Mat::Skin,skin,move|p| p.y-hem),
        ])
    }else{
        let mut z=vec![
            zone(Mat::Rubber,INK,|p|p.y-0.36),
            zone(Mat::Rubber,trim,|p|p.y-0.328),
            zone(Mat::Rubber,INK,|p|p.y-0.295)
        ];
        if skull{
            z.push(zone(Mat::Fabric,BONE,|p| (p.x.abs()-leg_x(p.y)).abs().max(p.y-0.807).max(0.145-p.y)-0.025));
            z.push(zone(Mat::Fabric,BONE,|p| (p.y-0.91+0.29*p.x.abs()).abs().max(p.x.abs()-0.125)-0.032));
        }
        paint_zones(pants,Mat::Fabric,main,&z)
    };
    let top=match i {
        9=>{
            let edge=|p:Vec3|p.y-0.36*p.x.abs();
            paint_zones(top,Mat::Fabric,main,&[
                zone(Mat::Fabric,FOAM,move|p|edge(p)-1.257),
                zone(Mat::Fabric,main,move|p|edge(p)-1.222),
                zone(Mat::Fabric,GOLD,move|p|edge(p)-1.204),
                zone(Mat::Fabric,main,move|p|edge(p)-1.159),
                zone(Mat::Skin,skin,|p| (0.173-p.x.abs()-0.13*smoothstep(1.32,1.60,p.y)).min(1.410+1.6*p.x.abs()-p.y)),
            ])
        }
        10=>paint_zones(top,Mat::Skin,skin,&[
            zone(Mat::Skin,rgb(0x354753),|p| (arm_co(p).x-0.129).abs().max(0.211-p.x)-0.021),
        ]),
        11=>{
            let (trunk,arms)=split(&top,&|p|p.x.abs()-0.171);
            let mut z=vec![];
            for j in (0..5).rev() {
                let edge=move|p:Vec3|p.y-1.144-j as f32*0.061+0.045*(p.x/0.157).powi(2);
                z.push(zone(Mat::Fabric,BONE,move|p|edge(p)-0.014));
                z.push(zone(Mat::Fabric,main,move|p|edge(p)+0.014));
            }
            z.push(zone(Mat::Fabric,BONE,|p|p.x.abs()-0.022));

            let ribs=paint_zones(trunk,Mat::Fabric,main,&z);
            let limbs=paint_zones(arms,Mat::Fabric,main,&[
                zone(Mat::Fabric,BONE,|p|arm_co(ax(p)).y.abs()-0.022)
            ]);
            ribs.with(limbs)
        }
        _=>paint_zones(top,Mat::Rubber,INK,&[
            zone(Mat::Fabric,main,|p| (0.132-p.x.abs()).max(1.08-p.y).max(p.y-1.33)),
            zone(Mat::Rubber,SURF,|p| (p.y-1.23-0.45*p.x.abs()).abs()-0.019),
            zone(Mat::Knit,trim,|p| (0.21-p.x.abs()).max(0.095-arm_co(ax(p)).x)),
            zone(Mat::Skin,skin,|p| (0.21-p.x.abs()).max(0.120-arm_co(ax(p)).x)),
            zone(Mat::Rubber,INK,|p| (0.31-p.x.abs()).max(0.37-arm_co(ax(p)).x)),
        ]),
    };
    k.cloth(top,Mask::Body,1.35,3);
    k.cloth(pants,Mask::Leg,1.35,3);
    if beach {
        bare_arms(&mut k,&f,0.418,skin,mul_rgb(skin,0.9),true,800);
        arm_welt(&mut k,&field,0.412,0.028,0.005,Mat::Rubber,trim);
        let cordage=curve(&[vec3(-0.068,1.49,-0.044),vec3(-0.046,1.414,-0.104),vec3(0.0,1.355,-0.123),vec3(0.046,1.414,-0.104),vec3(0.068,1.49,-0.044)],21);
        k.gear(cord_on(&field,&cordage,0.004,0.004,6).paint(Mat::Fabric,INK),Mask::Torso,0.6,1);
        let at=project(&field,vec3(0.0,1.34,-0.13),0.008).0;
        k.gear(bbox(vec3(0.024,0.04,0.011),0.005,2).at(at).paint(Mat::MetalPainted,if i==9{GOLD}else{SURF}),Mask::Torso,0.9,1);
        for s in [-1.0,1.0] {
            let p=curve(&[vec3(0.021*s,0.992,-0.123),vec3(0.002*s,0.974,-0.126),vec3(0.021*s,0.921,-0.13)],7);
            k.gear(cord_on(&field,&p,0.003,0.005,6).paint(Mat::Fabric,FOAM),Mask::Leg,0.7,1);
        }
    } else {
        gloves(&mut k,1.18,Mat::Rubber,INK,Some(main),0.065,trim,610);
        belt(&mut k,&field,1.003,0.051,Mat::Rubber,INK,trim,Mask::Leg);
        knee_pads(&mut k,&field,if skull{BONE}else{trim},Mat::Plastic,INK,INK);
        let pouch=pouch(0.11,0.092,0.044,Mat::Fabric,INK,main,trim);
        k.bone(pouch.at(vec3(-0.099,0.969,0.134)),J::Hips,0.8,1);
    }
    let boot=Boot{top:if beach{0.136}else{0.24},shaft:1.04,wide:1.06,sole:0.028,toe:1.05};
    boots(&mut k,&boot,&BootLook{upper:if beach{main}else{INK},mat:Mat::Rubber,toe:Some(INK),sole:if skull{SURF}else{FOAM},lace:None,collar:trim,tris:490});
    if skull{ skull_head(&mut k) }else{ portrait(&mut k,i,skin,hair,trim) }
    k
}

fn head_piece(k:&mut Kit,m:MeshData,mat:Mat,c:Rgb){
    k.bone(m.paint(mat,c),J::Head,0.9,1);
}

fn portrait(k:&mut Kit,i:usize,skin:Rgb,hair:Rgb,trim:Rgb) {
    let diver=i==12;
    let h=Head::new(Face{
        width:if i==9{1.07}else{0.97},jaw:if i==9{1.09}else{0.96},
        nose_w:if i==9{1.22}else{0.91},angle:0.42,smile:0.004,
        cheek:0.59,neck:if diver{0.86}else{1.0},skin,hair,lips:mix_rgb(skin,rgb(0xA54641),0.43),
        blush:mul_rgb(skin,0.89),iris:if i==10{rgb(0x257683)}else{rgb(0x613522)},..Default::default()});
    if diver{
        let mut face=swim::dulse_face();
        face.skin=skin;
        face.wide=0.955;
        face.cheek=0.7;
        face.chin=0.84;
        face.brow_col=hair;
        face.iris=rgb(0x664235);
        face.hairline=None;
        let w=swim::Woman::new(face);
        k.cloth(w.face.mesh(1.46,&|p|1.47-p.y,3050),Mask::Neck,2.0,3);
        w.face.features(k);
    }else{
        k.cloth(h.mesh(1.47,2950),Mask::Neck,2.0,3);
        h.features(k);
    }
    let (lo,hi)=head_box();
    let cap=cap(&h,Line::default(),if i==9{0.019}else{0.010},|q|0.004*noise3(q*104.0,88));
    k.bone(hair_mesh_on(&h,&cap,lo,hi,0.004,1100,hair),J::Head,1.0,3);
    if i==10{
        let mut hairdo=Locks::new(hair,rgb(0xFFD477),29);
        for n in 0..16{
            let a=n as f32*22.5;
            let lift=0.015*(a*0.08).cos();
            hairdo.on(&h,&[(a,77.0,0.010),(a+32.0,52.0,0.028+lift),(a+68.0,if (32.0..230.0).contains(&a){-9.0}else{13.0}+lift*430.0,0.017)],0.026,0.54,8,6);
        }
        k.bone(hairdo.m,J::Head,0.88,2);
    } else {
        let y=if diver{1.752}else{1.695};
        let z=if diver{-0.096}else{-0.097};
        let ht=if diver{0.059}else{0.039};
        let pair=|size:Vec3,d:f32| bbox(size,0.005,2).ry(-0.23).at(vec3(0.040,y,z+d)).mirrored_x();
        head_piece(k,pair(vec3(0.084,ht,0.020),0.0),Mat::Rubber,trim);
        head_piece(k,pair(vec3(0.071,ht-0.011,0.016),-0.007),Mat::Plastic,if diver{rgb(0x167E96)}else{INK});
        let sides=curve(&[vec3(0.076,y,z+0.01),vec3(0.10,y,-0.038),vec3(0.102,1.715,0.015),vec3(0.093,1.701,0.05)],8);
        head_piece(k,cord(&sides,if diver{0.009}else{0.005},6).mirrored_x(),Mat::Rubber,INK);
        if diver {
            let straw=curve(&[vec3(0.063,1.601,-0.061),vec3(0.113,1.605,-0.037),vec3(0.120,1.677,-0.01),vec3(0.121,1.827,0.026)],14);
            head_piece(k,cord(&straw,0.011,10),Mat::Rubber,INK);
            head_piece(k,cord(&straw[11..],0.013,10),Mat::Plastic,trim);
            head_piece(k,sphere(1.0,14).scaled(vec3(0.056,0.055,0.056)).at(vec3(0.0,1.786,0.108)),Mat::Hair,hair);
            // Compact twin air bottles fixed to the harness.
            for x in [-0.048,0.048] {
                let at=vec3(x,1.284,0.142);
                let tank=lathe(&[vec2(0.0,-0.159),vec2(0.039,-0.145),vec2(0.041,-0.132),vec2(0.041,0.128),vec2(0.034,0.144),vec2(0.014,0.153),vec2(0.014,0.169),vec2(0.0,0.169)],14);
                k.bone(tank.at(at).paint(Mat::MetalPainted,FOAM),J::Chest,0.95,3);
                for (y,col) in [(0.095,trim),(0.060,INK),(-0.093,INK)]{
                    let band=lathe(&[vec2(0.04,y-0.012),vec2(0.044,y-0.011),vec2(0.044,y+0.011),vec2(0.04,y+0.012)],14);
                    k.bone(band.at(at).paint(Mat::Rubber,col),J::Chest,0.75,1);
                }
            }
            let hose=curve(&[vec3(0.048,1.444,0.143),vec3(0.104,1.511,0.063),vec3(0.125,1.491,-0.043),vec3(0.115,1.421,-0.081),vec3(0.086,1.334,-0.129)],15);
            k.gear(cord(&hose,0.009,8).paint(Mat::Rubber,INK),Mask::Collar,1.0,2);
        }
    }
}

fn skull_head(k:&mut Kit){
    let h=Head::new(Face{skin:INK,neck:1.12,jaw:0.94,chin:0.90,..Default::default()});
    let hood=|p:Vec3|h.sdf(p)-0.006;
    let shell=nets(vec3(-0.144,1.44,-0.16),vec3(0.144,1.89,0.16),0.004,0.002,&|p| hood(p).max(1.47-p.y));
    let bone=|p:Vec3|{
        let q=Head::local(p);
        let ocular=vec2((q.x.abs()-0.038)/0.032,(q.y+0.003-0.20*(q.x.abs()-0.038))/0.026).length()-1.0;
        let nose=vec2(q.x/0.013,(q.y+0.034)/0.017).length()-1.0;
        let mask=(q.x.abs()-0.048-0.028*smoothstep(-0.060,0.0,q.y)).max(0.035-q.z).max(-0.092-q.y).max(q.y-0.070);
        mask.max(-ocular*0.022).max(-nose*0.015)
    };
    let face=paint_zones(reduce(&shell,3980,&|p|if p.z<0.0{0.61}else{0.12}),Mat::Rubber,INK,&[
        zone(Mat::MetalPainted,BONE,bone),
        zone(Mat::Rubber,INK,|p| (p.y-1.627).abs().max(p.z+0.039)-0.004),
        zone(Mat::Rubber,INK,|p| ((p.x*200.0).cos()*0.01+0.005).max((p.y-1.627).abs()-0.014).max(p.z+0.039)),
    ]);
    k.cloth(face,Mask::Neck,1.9,3);
    let tip=project(&hood,vec3(0.036,1.69,-0.11),0.003).0;
    head_piece(k,sphere(1.0,10).scaled(vec3(0.010,0.007,0.008)).at(tip).mirrored_x(),Mat::Plastic,SURF);
}
