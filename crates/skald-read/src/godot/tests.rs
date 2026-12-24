use crate::gltf::{Doc, Shape, index, place};
use glam::Vec3;
use image::{Rgba, RgbaImage};
use std::path::{Path, PathBuf};

/// Ein kleines Projekt auf der Platte
struct Game(PathBuf);
impl Game {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("skald_godot_{name}_{}", std::process::id()));
        for (f, text) in files.iter().chain(&[("project.godot", "config_version=5\n")]) {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        Self(dir)
    }
    fn open(&self, f: &str) -> anyhow::Result<Doc> {
        crate::open(&self.0.join(f))
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn at(d: &Doc, name: &str) -> Vec<Vec3> {
    d.nodes().iter().filter(|n| n.name == name).map(|n| place(&n.global)).collect()
}
fn said(d: &Doc, what: &str) -> bool {
    d.notes.iter().any(|n| n.contains(what))
}

const CRATE: &str = r#"[gd_scene load_steps=4 format=3]
[ext_resource type="Material" path="res://art/wood.tres" id="1_w"]
[sub_resource type="BoxMesh" id="BoxMesh_1"]
size = Vector3(2, 2, 2)
material = ExtResource("1_w")
[sub_resource type="BoxShape3D" id="Box_2"]
size = Vector3(2, 2, 2)
[node name="Crate" type="StaticBody3D"]
script = ExtResource("9_gone")
[node name="Mesh" type="MeshInstance3D" parent="."]
mesh = SubResource("BoxMesh_1")
[node name="Shape" type="CollisionShape3D" parent="."]
shape = SubResource("Box_2")
[node name="Lamp" type="OmniLight3D" parent="Mesh"]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0)
light_color = Color(1, 0, 0, 1)
omni_range = 7.0
"#;
const WOOD: &str = r#"[gd_resource type="StandardMaterial3D" load_steps=3 format=3]
[ext_resource type="Texture2D" path="res://art/rough.png" id="1"]
[resource]
albedo_color = Color(0.5, 1, 1, 1)
metallic = 0.25
roughness_texture = ExtResource("1")
roughness_texture_channel = 1
uv1_scale = Vector3(3, 3, 3)
"#;
const LEVEL: &str = r#"[gd_scene load_steps=5 format=3 uid="uid://level"]
[ext_resource type="PackedScene" path="res://things/crate.tscn" id="1"]
[ext_resource type="PackedScene" path="res://art/tri.obj" id="2"]
[ext_resource type="PackedScene" path="res://gone.tscn" id="3"]
[sub_resource type="StandardMaterial3D" id="Red"]
albedo_color = Color(1, 0, 0, 1)
[node name="Level" type="Node3D"]
[node name="Hill" type="Node3D" parent="."]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 10, 0, 0)
[node name="Crate" parent="Hill" instance=ExtResource("1")]
transform = Transform3D(0, 0, 1, 0, 1, 0, -1, 0, 0, 0, 5, 0)
[node name="Lamp" parent="Hill/Crate/Mesh" index="0"]
light_energy = 2.0
[node name="Crate2" parent="." instance=ExtResource("1")]
[node name="Mesh" parent="Crate2" index="0"]
visible = false
[node name="Tri" parent="." instance=ExtResource("2")]
[node name="Lost" parent="." instance=ExtResource("3")]
[node name="Under" type="MeshInstance3D" parent="Lost"]
[node name="Ball" type="CSGSphere3D" parent="."]
radius = 3.0
material = SubResource("Red")
[node name="Cut" type="CSGBox3D" parent="."]
operation = 2
[node name="View" type="Camera3D" parent="."]
transform = Transform3D(0, 0, 1, 0, 1, 0, -1, 0, 0, 1, 2, 3)
fov = 60.0
[node name="Music" type="AudioStreamPlayer" parent="."]
[connection signal="x" from="." to="." method="y"]
"#;

fn level(name: &str) -> (Game, Doc) {
    let tri = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let g = Game::new(
        name,
        &[("levels/a.tscn", LEVEL), ("things/crate.tscn", CRATE), ("art/wood.tres", WOOD), ("art/tri.obj", tri)],
    );
    RgbaImage::from_pixel(2, 2, Rgba([10, 200, 30, 255])).save(g.0.join("art/rough.png")).unwrap();
    let d = g.open("levels/a.tscn").unwrap();
    (g, d)
}
#[test]
fn scenes_stand_inside_scenes() {
    let (_g, d) = level("tree");
    assert_eq!(at(&d, "Crate"), [Vec3::new(10.0, 5.0, 0.0)]);
    assert_eq!(at(&d, "Shape-colonly"), [Vec3::new(10.0, 5.0, 0.0), Vec3::ZERO]);
    let n = d.nodes();
    let mesh = |name: &str| n.iter().filter(|n| n.name == name).map(|n| n.mesh).collect::<Vec<_>>();
    assert!(mesh("Mesh")[0].is_some() && mesh("Mesh")[1].is_none(), "the second one is hidden");
    assert!(mesh("Shape-colonly")[0].is_some() && mesh("Shape-colonly")[0] == mesh("Shape-colonly")[1]);
    let covered = |n: &&crate::gltf::Node| d.list("nodes")[n.index]["extras"]["skald_body"] == true;
    assert_eq!(n.iter().filter(covered).filter(|n| !n.name.ends_with("-colonly")).count(), 2);
    let under = |mut k: usize| loop {
        match n[k].parent {
            Some(p) if n[p].name == "Tri" => break true,
            Some(p) => k = p,
            None => break false,
        }
    };
    assert!((0..n.len()).any(|k| n[k].mesh.is_some() && under(k)));
    assert!(n.iter().any(|n| n.name == "Ball" && n.mesh.is_some()) && mesh("Cut") == [None]);
}
#[test]
fn lamps_and_cameras_keep_what_the_inner_scene_says() {
    let (_g, d) = level("light");
    let l = d.lamps(&d.nodes());
    assert_eq!(l.len(), 1, "the other hangs on something hidden");
    assert_eq!((l[0].shape, l[0].range, l[0].power), (Shape::Point, Some(7.0), 160.0));
    assert!(l[0].color.distance(Vec3::X) < 1e-4 && l[0].pos.distance(Vec3::new(10.0, 6.0, 0.0)) < 1e-4);
    let c = &d.cameras(&d.nodes())[0];
    assert!((c.fov - 60.0).abs() < 1e-3 && c.pos == Vec3::new(1.0, 2.0, 3.0));
    assert!(c.dir.distance(Vec3::NEG_X) < 1e-4, "{}", c.dir);
}
#[test]
fn materials_bring_their_pictures() {
    let (_g, d) = level("look");
    let m = d.list("materials").iter().find(|m| m["name"] == "wood").unwrap();
    let p = &m["pbrMetallicRoughness"];
    assert!((p["baseColorFactor"][0].as_f64().unwrap() - 0.214).abs() < 1e-3);
    assert_eq!((p["metallicFactor"].as_f64(), p["roughnessFactor"].as_f64()), (Some(0.25), Some(1.0)));
    let t = &p["metallicRoughnessTexture"];
    assert_eq!(t["extensions"]["KHR_texture_transform"]["scale"][0], 3.0);
    assert_eq!(d.image(index(&t["index"]).unwrap()).unwrap().get_pixel(0, 0).0, [255, 200, 255, 255]);
    let ball = d.nodes().iter().find(|n| n.name == "Ball").and_then(|n| n.mesh).unwrap();
    let own = index(&d.list("meshes")[ball]["primitives"][0]["material"]).unwrap();
    assert_eq!(d.list("materials")[own]["name"], "Red");
}
#[test]
fn a_grey_picture_is_not_read_from_its_opacity() {
    let grey = WOOD.replace("texture_channel = 1", "texture_channel = 4");
    let level = "[gd_scene format=3]\n[ext_resource path=\"res://wood.tres\" id=\"1\"]\n[sub_resource \
                 type=\"BoxMesh\" id=\"B\"]\nmaterial = ExtResource(\"1\")\n[node name=\"A\" \
                 type=\"MeshInstance3D\"]\nmesh = SubResource(\"B\")\n";
    let g = Game::new("grey", &[("a.tscn", level), ("wood.tres", grey.as_str()), ("art/none.txt", "")]);
    RgbaImage::from_pixel(2, 2, Rgba([90, 90, 90, 255])).save(g.0.join("art/rough.png")).unwrap();
    let d = g.open("a.tscn").unwrap();
    let t = &d.list("materials")[0]["pbrMetallicRoughness"]["metallicRoughnessTexture"];
    assert_eq!(d.image(index(&t["index"]).unwrap()).unwrap().get_pixel(0, 0).0, [255, 90, 255, 255]);
}
#[test]
fn what_is_missing_is_named() {
    let (_g, d) = level("notes");
    for s in ["gone.tscn", "Scripts are left out", "Cut", "Sounds are left out", "Music"] {
        assert!(said(&d, s), "{s}: {:?}", d.notes);
    }
}
#[test]
fn a_scene_cannot_contain_itself() {
    let own = "[gd_scene format=3]\n[ext_resource path=\"res://a.tscn\" id=\"1\"]\n[node name=\"A\" type=\"Node\"]\n\
               [node name=\"B\" parent=\".\" instance=ExtResource(\"1\")]\n";
    let g = Game::new("round", &[("a.tscn", own), ("b.tscn", "[gd_scene]\n[node name=\"A\" type=\"Timer\"]\n")]);
    assert!(format!("{:#}", g.open("a.tscn").map(|_| ()).unwrap_err()).contains("contains itself"));
    assert!(g.open("b.tscn").map(|_| ()).unwrap_err().to_string().contains("nothing in"));
    assert!(crate::open(Path::new("no/such.tscn")).is_err());
}
#[test]
fn many_of_one_mesh_and_the_sizes_of_godot_three() {
    let many = "[gd_scene format=3]\n[sub_resource type=\"PlaneMesh\" id=\"P\"]\n\
                [sub_resource type=\"MultiMesh\" id=\"M\"]\ntransform_format = 1\nuse_colors = true\n\
                instance_count = 2\nmesh = SubResource(\"P\")\n\
                buffer = PackedFloat32Array(1, 0, 0, 4, 0, 1, 0, 5, 0, 0, 1, 6, 1, 1, 1, 1, \
                2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 7, 1, 1, 1, 1)\n\
                [node name=\"Grass\" type=\"MultiMeshInstance3D\"]\nmultimesh = SubResource(\"M\")\n";
    let old = "[gd_scene format=2]\n[sub_resource type=\"SphereMesh\" id=1]\n\
               [node name=\"A\" type=\"MeshInstance\"]\nmesh = SubResource( 1 )\nmaterial/0 = null\n";
    let g = Game::new("many", &[("a.tscn", many), ("b.tscn", old)]);
    let d = g.open("a.tscn").unwrap();
    let all = d.instances(d.nodes()[0].index).unwrap().unwrap();
    assert_eq!(all.iter().map(place).collect::<Vec<_>>(), [Vec3::new(4.0, 5.0, 6.0), Vec3::new(0.0, 0.0, 7.0)]);
    assert!((all[1].x_axis.length() - 2.0).abs() < 1e-4);
    let d = g.open("b.tscn").unwrap();
    let p = index(&d.list("meshes")[0]["primitives"][0]["attributes"]["POSITION"]).unwrap();
    let high = d.vecs::<3>(p).unwrap().iter().map(|v| v[1]).fold(0.0, f32::max);
    assert!((high - 1.0).abs() < 1e-4, "{high}");
}
