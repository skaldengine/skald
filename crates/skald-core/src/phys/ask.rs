//! Fragen zwischen zwei Formen, von denen eine ein `Stone` sein kann. Alles andere beantwortet parry selbst.
use super::{Stone, V};
use rapier3d::{
    parry::query::{
        ClosestPoints, Contact, ContactManifold, DefaultQueryDispatcher as Usual, NonlinearRigidMotion,
        PersistentQueryDispatcher, QueryDispatcher, ShapeCastHit, ShapeCastOptions, ShapeDistance, ShapeIntersection,
        Unsupported,
        details::{ContactManifoldsWorkspace, NormalConstraints, *},
    },
    parry::{bounding_volume::BoundingVolume, shape::Shape},
    prelude::*,
};

type Answer<T> = Result<T, Unsupported>;
#[derive(Clone, Copy)]
pub struct Ask;

/// Welche der beiden Formen der Stein ist. Stein gegen etwas aus vielen Teilen bleibt der übliche Weg
enum Pair<'a> {
    First(&'a Stone),
    Second(&'a Stone),
}
fn pair<'a>(a: &'a dyn Shape, b: &'a dyn Shape) -> Option<Pair<'a>> {
    // Erst fragen, ob es ein Stein ist: `as_composite_shape` legte ihm sonst eigene Dreiecke an
    let single =
        |s: &dyn Shape| Stone::of(s).is_none() && s.as_composite_shape().is_none() && s.as_heightfield().is_none();
    match (Stone::of(a), Stone::of(b)) {
        (Some(s), None) if single(b) => Some(Pair::First(s)),
        (None, Some(s)) if single(a) => Some(Pair::Second(s)),
        _ => None,
    }
}
fn less(p: &Pose, k: f32) -> Pose {
    Pose::from_parts(p.translation / k, p.rotation)
}

impl QueryDispatcher for Ask {
    fn intersection_test(&self, at: &Pose, a: &dyn Shape, b: &dyn Shape) -> Answer<ShapeIntersection> {
        let r = match pair(a, b) {
            Some(Pair::First(s)) => {
                s.shrunk(b, |b| intersection_test_composite_shape_shape(&Usual, &less(at, s.size()), s.mesh(), b))
            }
            Some(Pair::Second(s)) => {
                s.shrunk(a, |a| intersection_test_shape_composite_shape(&Usual, &less(at, s.size()), a, s.mesh()))
            }
            None => return Usual.intersection_test(at, a, b),
        };
        r.ok_or(Unsupported)
    }
    fn distance(&self, at: &Pose, a: &dyn Shape, b: &dyn Shape) -> Answer<ShapeDistance> {
        let r = match pair(a, b) {
            Some(Pair::First(s)) => s.shrunk(b, |b| {
                let d = distance_composite_shape_shape(&Usual, &less(at, s.size()), s.mesh(), b);
                ShapeDistance { distance: d.distance * s.size(), ..d }
            }),
            Some(Pair::Second(s)) => s.shrunk(a, |a| {
                let d = distance_shape_composite_shape(&Usual, &less(at, s.size()), a, s.mesh());
                ShapeDistance { distance: d.distance * s.size(), ..d }
            }),
            None => return Usual.distance(at, a, b),
        };
        r.ok_or(Unsupported)
    }
    fn contact(&self, at: &Pose, a: &dyn Shape, b: &dyn Shape, reach: f32) -> Answer<Option<Contact>> {
        let r = match pair(a, b) {
            Some(Pair::First(s)) => s.shrunk(b, |b| {
                let c = contact_composite_shape_shape(&Usual, &less(at, s.size()), s.mesh(), b, reach / s.size());
                c.map(|c| s.grow_contact(c))
            }),
            Some(Pair::Second(s)) => s.shrunk(a, |a| {
                let c = contact_shape_composite_shape(&Usual, &less(at, s.size()), a, s.mesh(), reach / s.size());
                c.map(|c| s.grow_contact(c))
            }),
            None => return Usual.contact(at, a, b, reach),
        };
        r.ok_or(Unsupported)
    }
    fn closest_points(&self, at: &Pose, a: &dyn Shape, b: &dyn Shape, reach: f32) -> Answer<ClosestPoints> {
        let grow = |p: ClosestPoints, k: f32| match p {
            ClosestPoints::WithinMargin(a, b) => ClosestPoints::WithinMargin(a * k, b * k),
            p => p,
        };
        let r = match pair(a, b) {
            Some(Pair::First(s)) => s.shrunk(b, |b| {
                let at = less(at, s.size());
                grow(closest_points_composite_shape_shape(&Usual, &at, s.mesh(), b, reach / s.size()), s.size())
            }),
            Some(Pair::Second(s)) => s.shrunk(a, |a| {
                let at = less(at, s.size());
                grow(closest_points_shape_composite_shape(&Usual, &at, a, s.mesh(), reach / s.size()), s.size())
            }),
            None => return Usual.closest_points(at, a, b, reach),
        };
        r.ok_or(Unsupported)
    }
    fn cast_shapes(
        &self,
        at: &Pose,
        way: V,
        a: &dyn Shape,
        b: &dyn Shape,
        o: ShapeCastOptions,
    ) -> Answer<Option<ShapeCastHit>> {
        let small = |k: f32| ShapeCastOptions { target_distance: o.target_distance / k, ..o };
        let grow = |h: ShapeCastHit, k: f32| ShapeCastHit { witness1: h.witness1 * k, witness2: h.witness2 * k, ..h };
        let r = match pair(a, b) {
            Some(Pair::First(s)) => s.shrunk(b, |b| {
                let k = s.size();
                cast_shapes_composite_shape_shape(&Usual, &less(at, k), way / k, s.mesh(), b, small(k))
                    .map(|h| grow(h, k))
            }),
            Some(Pair::Second(s)) => s.shrunk(a, |a| {
                let k = s.size();
                cast_shapes_shape_composite_shape(&Usual, &less(at, k), way / k, a, s.mesh(), small(k))
                    .map(|h| grow(h, k))
            }),
            None => return Usual.cast_shapes(at, way, a, b, o),
        };
        r.ok_or(Unsupported)
    }
    fn cast_shapes_nonlinear(
        &self,
        m1: &NonlinearRigidMotion,
        a: &dyn Shape,
        m2: &NonlinearRigidMotion,
        b: &dyn Shape,
        from: f32,
        to: f32,
        stop: bool,
    ) -> Answer<Option<ShapeCastHit>> {
        Usual.cast_shapes_nonlinear(m1, a, m2, b, from, to, stop)
    }
}

impl<M, C> PersistentQueryDispatcher<M, C> for Ask
where
    M: Default + Clone + Send + Sync,
    C: Default + Copy + Send + Sync,
{
    fn contact_manifolds(
        &self,
        at: &Pose,
        a: &dyn Shape,
        b: &dyn Shape,
        reach: f32,
        out: &mut Vec<ContactManifold<M, C>>,
        space: &mut Option<ContactManifoldsWorkspace>,
    ) -> Answer<()> {
        let stone = pair(a, b);
        if space.is_none() && (stone.is_some() || out.len() > 1) {
            // Mehrere Flächen ohne Merkzettel hat nur, wer gerade eben noch eine Form aus vielen Teilen war
            out.clear();
            *space = Some(Shifting.into());
        }
        match stone {
            Some(Pair::First(s)) => lean(s, at, b, reach, out, false),
            Some(Pair::Second(s)) => lean(s, &at.inverse(), a, reach, out, true),
            None => return Usual.contact_manifolds(at, a, b, reach, out, space),
        }
        Ok(())
    }
    fn contact_manifold_convex_convex(
        &self,
        at: &Pose,
        a: &dyn Shape,
        b: &dyn Shape,
        n1: Option<&dyn NormalConstraints>,
        n2: Option<&dyn NormalConstraints>,
        reach: f32,
        out: &mut ContactManifold<M, C>,
    ) -> Answer<()> {
        Usual.contact_manifold_convex_convex(at, a, b, n1, n2, reach, out)
    }
}
/// Sagt rapier, dass die Flächen dieses Paars von Schritt zu Schritt andere Nummern haben. Ohne das merkt sich sein Löser
/// die Nummer einer Fläche, die es nicht mehr gibt, rechnet mit einer falschen oder bricht ab
struct Shifting;
impl WorkspaceData for Shifting {
    fn as_typed_workspace_data(&self) -> TypedWorkspaceData<'_> {
        TypedWorkspaceData::Custom
    }
    fn clone_dyn(&self) -> Box<dyn WorkspaceData> {
        Box::new(Self)
    }
}
/// Ein loser Körper lehnt am Stein: jedes Dreieck in seiner Nähe gibt eine Fläche. `at`: er vom Stein aus gesehen
fn lean<M, C>(s: &Stone, at: &Pose, b: &dyn Shape, reach: f32, out: &mut Vec<ContactManifold<M, C>>, flipped: bool)
where
    M: Default + Clone + Send + Sync,
    C: Default + Copy + Send + Sync,
{
    let mut old = std::mem::take(out);
    let back = at.inverse();
    for k in s.near(&b.compute_aabb(at).loosened(reach)) {
        // Wer schon im letzten Schritt anlag, weiß noch, mit welcher Kraft
        let known = old.iter().position(|m| k == if flipped { m.subshape2 } else { m.subshape1 });
        let mut m = known.map_or_else(
            || {
                if flipped {
                    ContactManifold::with_data(0, k, M::default())
                } else {
                    ContactManifold::with_data(k, 0, M::default())
                }
            },
            |i| old.swap_remove(i),
        );
        let t = s.triangle(k);
        let _ = if flipped {
            Usual.contact_manifold_convex_convex(&back, b, &t, None, None, reach, &mut m)
        } else {
            Usual.contact_manifold_convex_convex(at, &t, b, None, None, reach, &mut m)
        };
        out.push(m);
    }
}
