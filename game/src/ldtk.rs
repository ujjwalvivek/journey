/**--------------------------------------------------------------------------------
 *!  LDtk level reader (ADR D-011).
 *?  Reads the parts of an LDtk 1.5 project the game uses: the Materials IntGrid
 *?  and the Entities layer of one level. Everything else in the file (editor
 *?  settings, colours, iids) is ignored. Levels are authored in LDtk or with
 *?  tools/ldtk/ldtk.py; game/assets/levels/foundry.ldtk holds the floors.
 *--------------------------------------------------------------------------------**/
use serde::Deserialize;

pub const MATERIALS_LAYER: &str = "Materials";
pub const ENTITIES_LAYER: &str = "Entities";

//? IntGrid values of the Materials layer (must match tools/ldtk/ldtk.py).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Stone,
    Brick,
    Bronze,
    Timber,
    Molten,
}

impl Material {
    pub fn from_value(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Stone),
            2 => Some(Self::Brick),
            3 => Some(Self::Bronze),
            4 => Some(Self::Timber),
            5 => Some(Self::Molten),
            _ => None,
        }
    }
}

//? One level, in level pixels: origin at the top-left, y down.
#[derive(Debug, Clone)]
pub struct LdtkLevel {
    pub identifier: String,
    //* Where the level lies in the LDtk world, in pixels: the floors sit one under the other.
    pub world_y: f32,
    pub cols: usize,
    pub rows: usize,
    pub grid_size: usize,
    //* Row-major, `cols * rows` IntGrid values; 0 is empty.
    pub materials: Vec<u8>,
    pub entities: Vec<LdtkEntity>,
}

#[derive(Debug, Clone)]
pub struct LdtkEntity {
    pub identifier: String,
    //* Pivot position in level pixels.
    pub px: [f32; 2],
    pub size: [f32; 2],
    //* Enum or string fields by name, e.g. an Enemy's "kind".
    pub fields: Vec<(String, String)>,
}

impl LdtkLevel {
    pub fn material_at(&self, col: usize, row: usize) -> Option<Material> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        Material::from_value(self.materials[row * self.cols + col])
    }

    //? Which floor's look it has: a floor cut for the workshop's benchmark is painted as
    //? the floor it was cut from.
    pub fn look(&self) -> &str {
        match self.identifier.strip_prefix(crate::workshop::CUT) {
            Some(floor) if crate::level::FLOORS.contains(&floor) => floor,
            _ => &self.identifier,
        }
    }

    pub fn field(entity: &LdtkEntity, name: &str) -> Option<String> {
        entity
            .fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }
}

#[derive(Deserialize)]
struct ProjectJson {
    levels: Vec<LevelJson>,
}

#[derive(Deserialize)]
struct LevelJson {
    identifier: String,
    #[serde(rename = "worldY", default)]
    world_y: f32,
    #[serde(rename = "layerInstances")]
    layer_instances: Option<Vec<LayerJson>>,
}

#[derive(Deserialize)]
struct LayerJson {
    #[serde(rename = "__identifier")]
    identifier: String,
    #[serde(rename = "__cWid")]
    c_wid: usize,
    #[serde(rename = "__cHei")]
    c_hei: usize,
    #[serde(rename = "__gridSize")]
    grid_size: usize,
    #[serde(rename = "intGridCsv", default)]
    int_grid_csv: Vec<u8>,
    #[serde(rename = "entityInstances", default)]
    entity_instances: Vec<EntityJson>,
}

#[derive(Deserialize)]
struct EntityJson {
    #[serde(rename = "__identifier")]
    identifier: String,
    px: [f32; 2],
    #[serde(default)]
    width: f32,
    #[serde(default)]
    height: f32,
    #[serde(rename = "fieldInstances", default)]
    field_instances: Vec<FieldJson>,
}

#[derive(Deserialize)]
struct FieldJson {
    #[serde(rename = "__identifier")]
    identifier: String,
    #[serde(rename = "__value")]
    value: serde_json::Value,
}

//? Read one level from a project. `level` = None takes the first level.
pub fn read_level(project_json: &str, level: Option<&str>) -> Result<LdtkLevel, String> {
    let project: ProjectJson =
        serde_json::from_str(project_json).map_err(|e| format!("not an LDtk project: {e}"))?;
    let found = match level {
        Some(name) => project.levels.into_iter().find(|l| l.identifier == name),
        None => project.levels.into_iter().next(),
    }
    .ok_or_else(|| format!("level {} not found", level.unwrap_or("(first)")))?;

    let layers = found.layer_instances.ok_or_else(|| {
        format!(
            "level {} is saved in a separate file; external levels are not supported",
            found.identifier
        )
    })?;
    let materials = layers
        .iter()
        .find(|l| l.identifier == MATERIALS_LAYER)
        .ok_or_else(|| format!("level {} has no {MATERIALS_LAYER} layer", found.identifier))?;
    if materials.int_grid_csv.len() != materials.c_wid * materials.c_hei {
        return Err(format!(
            "level {}: {MATERIALS_LAYER} has {} cells, expected {}",
            found.identifier,
            materials.int_grid_csv.len(),
            materials.c_wid * materials.c_hei
        ));
    }

    let entities = layers
        .iter()
        .find(|l| l.identifier == ENTITIES_LAYER)
        .map(|l| {
            l.entity_instances
                .iter()
                .map(|e| LdtkEntity {
                    identifier: e.identifier.clone(),
                    px: e.px,
                    size: [e.width, e.height],
                    fields: e
                        .field_instances
                        .iter()
                        .filter_map(|f| {
                            f.value
                                .as_str()
                                .map(|v| (f.identifier.clone(), v.to_string()))
                        })
                        .collect(),
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(LdtkLevel {
        identifier: found.identifier,
        world_y: found.world_y,
        cols: materials.c_wid,
        rows: materials.c_hei,
        grid_size: materials.grid_size,
        materials: materials.int_grid_csv.clone(),
        entities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUNDRY: &str = include_str!("../assets/levels/foundry.ldtk");

    #[test]
    fn reads_floor_one() {
        let level = read_level(FOUNDRY, Some("Floor1_BellTower")).unwrap();
        assert_eq!(level.grid_size, 16);
        assert_eq!(level.materials.len(), level.cols * level.rows);
        let count = |name: &str| {
            level
                .entities
                .iter()
                .filter(|e| e.identifier == name)
                .count()
        };
        assert_eq!(count("PlayerStart"), 1);
        assert_eq!(count("Exit"), 1);
        assert!(count("Enemy") >= 1);
        let enemy = level
            .entities
            .iter()
            .find(|e| e.identifier == "Enemy")
            .unwrap();
        assert_eq!(LdtkLevel::field(enemy, "kind").as_deref(), Some("Ringer"));
        //? The tower's left wall is stone.
        assert_eq!(level.material_at(0, 10), Some(Material::Stone));
    }

    #[test]
    fn first_level_when_none_named() {
        assert!(read_level(FOUNDRY, None).is_ok());
    }

    #[test]
    fn reports_missing_level() {
        assert!(read_level(FOUNDRY, Some("Nowhere")).is_err());
        assert!(read_level("{}", None).is_err());
    }
}
