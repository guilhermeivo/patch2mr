// Copyright (C) 2026  Guilherme Ivo bozi
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU General Public License as published by the Free Software
// Foundation, either version 3 of the License, or (at your option) any later
// version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
// FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use super::model::{MaintainersTable, Role};

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub trait TableSaver<T: Role> {
    fn save(
        &self,
        table: &MaintainersTable<T>,
    ) -> Result<(), Box<dyn std::error::Error>>;
}

// json
pub struct JsonSaver<'a> {
    pub pretty: bool,
    pub output: &'a Path,
}

impl<'a, T: Role> TableSaver<T> for JsonSaver<'a> {
    fn save(
        &self,
        table: &MaintainersTable<T>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut output_path = self.output.to_path_buf();
        output_path.push("maintainers.json");

        let json_string = if self.pretty {
            serde_json::to_string_pretty(&table.0)
        } else {
            serde_json::to_string(&table.0)
        };
        std::fs::write(&output_path, json_string?)?;

        Ok(())
    }
}

// MAINTAINERS
pub struct MaintainersSaver<'a> {
    pub output: &'a Path,
}

impl<'a, T: Role> TableSaver<T> for MaintainersSaver<'a> {
    fn save(
        &self,
        table: &MaintainersTable<T>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut by_key: Vec<_> = table.0.iter().collect();
        by_key.sort_by_key(|&(k, _)| k);

        let mut output_path = self.output.to_path_buf();
        output_path.push("MAINTAINERS");

        let file = File::create(output_path)?;
        let mut writer = BufWriter::new(file);

        writeln!(
            writer,
            "Maintainers List\n\
            ----------------\n"
        )?;

        for (_, maintainer) in by_key.iter() {
            writeln!(writer, "{}", maintainer)?;
        }

        writer.flush()?;
        Ok(())
    }
}

impl<T: Role> MaintainersTable<T> {
    pub fn save_with<E: TableSaver<T>>(
        &self,
        saver: &E,
    ) -> Result<(), Box<dyn std::error::Error>> {
        saver.save(self)
    }
}
