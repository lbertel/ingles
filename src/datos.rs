//! Sesiones, errores y repaso espaciado en SQLite. Nunca se guarda audio.
use crate::Res;
use rusqlite::{Connection, OptionalExtension, params};
use std::{cell::Cell, collections::HashMap, path::Path};

/// Días hasta el repaso siguiente según los aciertos seguidos.
const DIAS: [i64; 6] = [1, 3, 7, 14, 30, 60];

#[derive(Clone)]
pub struct Error {
    pub id: i64,
    pub dicho: String,
    pub correcto: String,
    aciertos: i64,
}

pub struct Datos {
    db: Connection,
    /// Se crea con el primer turno, para no llenar la base de sesiones vacías.
    sesion: Cell<Option<i64>>,
    nivel: Cell<&'static str>,
}

impl Datos {
    pub fn abrir(ruta: &Path) -> Res<Self> {
        let db = Connection::open(ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
        Self::preparar(db)
    }

    fn preparar(db: Connection) -> Res<Self> {
        db.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = db.pragma_query_value(None, "user_version", |f| f.get(0))?;
        if version > 6 { return Err(format!("la base de datos es de una versión más nueva ({version})").into()); }
        if version < 1 {
            db.execute_batch(
                "BEGIN;
                CREATE TABLE sesiones(
                    id INTEGER PRIMARY KEY,
                    inicio TEXT NOT NULL DEFAULT (datetime('now')),
                    fin TEXT NOT NULL DEFAULT (datetime('now')));
                CREATE TABLE turnos(
                    id INTEGER PRIMARY KEY,
                    sesion INTEGER NOT NULL REFERENCES sesiones(id),
                    usuario TEXT NOT NULL,
                    profesor TEXT NOT NULL);
                CREATE TABLE errores(
                    id INTEGER PRIMARY KEY,
                    sesion INTEGER REFERENCES sesiones(id),
                    dicho TEXT NOT NULL,
                    correcto TEXT NOT NULL UNIQUE,
                    aciertos INTEGER NOT NULL DEFAULT 0,
                    fallos INTEGER NOT NULL DEFAULT 0,
                    toca TEXT NOT NULL DEFAULT (date('now','localtime')));
                PRAGMA user_version = 1;
                COMMIT;",
            )?;
        }
        if version < 2 {
            db.execute_batch(
                "BEGIN;
                ALTER TABLE sesiones ADD COLUMN situacion TEXT NOT NULL DEFAULT 'libre';
                PRAGMA user_version = 2;
                COMMIT;",
            )?;
        }
        if version < 3 {
            db.execute_batch(
                "BEGIN;
                CREATE TABLE ajustes(clave TEXT PRIMARY KEY, valor TEXT NOT NULL);
                PRAGMA user_version = 3;
                COMMIT;",
            )?;
        }
        if version < 4 {
            // Lo anterior a los niveles era siempre A2.
            db.execute_batch(
                "BEGIN;
                ALTER TABLE sesiones ADD COLUMN nivel TEXT NOT NULL DEFAULT 'A2';
                PRAGMA user_version = 4;
                COMMIT;",
            )?;
        }
        if version < 5 {
            db.execute_batch(
                "BEGIN;
                CREATE TABLE lecciones(
                    clave TEXT PRIMARY KEY,
                    aciertos INTEGER NOT NULL,
                    total INTEGER NOT NULL,
                    hecha TEXT NOT NULL DEFAULT (datetime('now')));
                PRAGMA user_version = 5;
                COMMIT;",
            )?;
        }
        if version < 6 {
            // `nivel` es el último superado, o vacío si no superó ninguno.
            db.execute_batch(
                "BEGIN;
                CREATE TABLE pruebas(
                    id INTEGER PRIMARY KEY,
                    habilidad TEXT NOT NULL,
                    nivel TEXT NOT NULL,
                    hecha TEXT NOT NULL DEFAULT (datetime('now')));
                PRAGMA user_version = 6;
                COMMIT;",
            )?;
        }
        Ok(Self { db, sesion: Cell::new(None), nivel: Cell::new("A2") })
    }

    /// Lo que se guarde a partir de ahora será de otra sesión.
    pub fn nueva_sesion(&self, nivel: &'static str) {
        self.nivel.set(nivel);
        self.sesion.set(None);
    }

    /// Preferencias del usuario.
    pub fn ajuste(&self, clave: &str) -> Res<Option<String>> {
        Ok(self.db.query_row("SELECT valor FROM ajustes WHERE clave = ?", [clave], |f| f.get(0)).optional()?)
    }

    pub fn cambiar_ajuste(&self, clave: &str, valor: &str) -> Res<()> {
        self.db.execute("INSERT OR REPLACE INTO ajustes(clave, valor) VALUES (?, ?)", [clave, valor])?;
        Ok(())
    }

    /// Guarda el resultado de la última vez que se hizo.
    pub fn guardar_leccion(&self, clave: &str, aciertos: usize, total: usize) -> Res<()> {
        self.db.execute("INSERT OR REPLACE INTO lecciones(clave, aciertos, total) VALUES (?, ?, ?)",
            params![clave, aciertos as i64, total as i64])?;
        Ok(())
    }

    /// Aciertos y total de cada lección hecha.
    pub fn lecciones(&self) -> Res<HashMap<String, (i64, i64)>> {
        let mut q = self.db.prepare("SELECT clave, aciertos, total FROM lecciones")?;
        let v = q.query_map([], |f| Ok((f.get(0)?, (f.get(1)?, f.get(2)?))))?.collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// `nivel`: la clave del último superado, o vacío.
    pub fn guardar_prueba(&self, habilidad: &str, nivel: &str) -> Res<()> {
        self.db.execute("INSERT INTO pruebas(habilidad, nivel) VALUES (?, ?)", [habilidad, nivel])?;
        Ok(())
    }

    /// Nivel y fecha de cada prueba de una habilidad, la más nueva primero.
    pub fn pruebas(&self, habilidad: &str) -> Res<Vec<(String, String)>> {
        let mut q = self.db.prepare(
            "SELECT nivel, strftime('%d/%m/%Y', hecha, 'localtime') FROM pruebas WHERE habilidad = ? ORDER BY id DESC")?;
        let v = q.query_map([habilidad], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Conversaciones hechas, frases en repaso y, de ellas, las acertadas tres veces seguidas o más.
    pub fn resumen(&self) -> Res<(i64, i64, i64)> {
        Ok(self.db.query_row(
            "SELECT (SELECT count(*) FROM sesiones), (SELECT count(*) FROM errores), (SELECT count(*) FROM errores WHERE aciertos >= 3)",
            [], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?)
    }

    /// Cuántas frases toca repasar hoy.
    pub fn cuantos_pendientes(&self) -> Res<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM errores WHERE toca <= date('now','localtime')", [], |f| f.get(0))?)
    }

    pub fn guardar_turno(&self, situacion: &str, usuario: &str, profesor: &str) -> Res<()> {
        let id = match self.sesion.get() {
            Some(id) => id,
            None => {
                self.db.execute("INSERT INTO sesiones(situacion, nivel) VALUES (?, ?)", [situacion, self.nivel.get()])?;
                self.db.last_insert_rowid()
            }
        };
        self.sesion.set(Some(id));
        self.db.execute("INSERT INTO turnos(sesion, usuario, profesor) VALUES (?, ?, ?)", params![id, usuario, profesor])?;
        self.db.execute("UPDATE sesiones SET fin = datetime('now') WHERE id = ?", [id])?;
        Ok(())
    }

    /// En cuántas sesiones se ha practicado una situación.
    pub fn veces(&self, situacion: &str) -> Res<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM sesiones WHERE situacion = ?", [situacion], |f| f.get(0))?)
    }

    /// Un error repetido no se duplica: vuelve a empezar su repaso.
    pub fn guardar_error(&self, dicho: &str, correcto: &str) -> Res<()> {
        self.db.execute(
            "INSERT INTO errores(sesion, dicho, correcto) VALUES (?, ?, ?)
             ON CONFLICT(correcto) DO UPDATE SET dicho = excluded.dicho, sesion = excluded.sesion,
                 aciertos = 0, fallos = fallos + 1, toca = excluded.toca",
            params![self.sesion.get(), dicho, correcto],
        )?;
        Ok(())
    }

    pub fn pendientes(&self, maximo: i64) -> Res<Vec<Error>> {
        let mut q = self.db.prepare(
            "SELECT id, dicho, correcto, aciertos FROM errores
             WHERE toca <= date('now','localtime') ORDER BY toca, id LIMIT ?",
        )?;
        let v = q.query_map([maximo], |f| {
            Ok(Error { id: f.get(0)?, dicho: f.get(1)?, correcto: f.get(2)?, aciertos: f.get(3)? })
        })?.collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Apunta el resultado y devuelve en cuántos días vuelve a tocar.
    pub fn repasado(&self, e: &Error, bien: bool) -> Res<i64> {
        let dias = if bien { DIAS[(e.aciertos as usize + 1).min(DIAS.len() - 1)] } else { DIAS[0] };
        self.db.execute(
            "UPDATE errores SET aciertos = ?, fallos = fallos + ?,
                 toca = date('now', 'localtime', ? || ' days') WHERE id = ?",
            params![if bien { e.aciertos + 1 } else { 0 }, !bien, format!("+{dias}"), e.id],
        )?;
        Ok(dias)
    }

    pub fn borrar_error(&self, id: i64) -> Res<()> {
        self.db.execute("DELETE FROM errores WHERE id = ?", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn repaso_espaciado() {
        let d = Datos::preparar(Connection::open_in_memory().unwrap()).unwrap();
        d.guardar_turno("reunion", "I has a dog", "Nice!").unwrap();
        d.guardar_turno("reunion", "Bye", "Bye!").unwrap();
        assert_eq!((d.veces("reunion").unwrap(), d.veces("libre").unwrap()), (1, 0));
        d.guardar_error("I has a dog", "I have a dog").unwrap();
        let mut dias = Vec::new();
        for bien in [true, true, false, true] {
            let e = d.pendientes(5).unwrap().pop().expect("debe tocar hoy");
            dias.push(d.repasado(&e, bien).unwrap());
            assert!(d.pendientes(5).unwrap().is_empty(), "ya no toca hoy");
            d.db.execute("UPDATE errores SET toca = date('now','localtime')", []).unwrap();
        }
        assert_eq!(dias, [3, 7, 1, 3]);
        // Repetir el error no lo duplica y lo devuelve al principio.
        d.guardar_error("I haves a dog", "I have a dog").unwrap();
        let p = d.pendientes(5).unwrap();
        assert_eq!((p.len(), p[0].aciertos, &*p[0].dicho), (1, 0, "I haves a dog"));
        d.borrar_error(p[0].id).unwrap();
        assert!(d.pendientes(5).unwrap().is_empty());
    }

    #[test]
    fn lecciones() {
        let d = Datos::preparar(Connection::open_in_memory().unwrap()).unwrap();
        d.guardar_leccion("a1-ser", 3, 6).unwrap();
        d.guardar_leccion("a1-ser", 5, 6).unwrap();
        assert_eq!(d.lecciones().unwrap(), HashMap::from([("a1-ser".to_owned(), (5, 6))]));
    }

    #[test]
    fn pruebas_de_nivel() {
        let d = Datos::preparar(Connection::open_in_memory().unwrap()).unwrap();
        d.guardar_prueba("leer", "").unwrap();
        d.guardar_prueba("leer", "A2").unwrap();
        d.guardar_prueba("hablar", "A1").unwrap();
        let niveles: Vec<_> = d.pruebas("leer").unwrap().into_iter().map(|p| p.0).collect();
        assert_eq!(niveles, ["A2", ""]);
        d.guardar_error("a", "b").unwrap();
        assert_eq!(d.resumen().unwrap(), (0, 1, 0));
    }

    #[test]
    fn ajustes() {
        let d = Datos::preparar(Connection::open_in_memory().unwrap()).unwrap();
        assert_eq!(d.ajuste("voz").unwrap(), None);
        d.cambiar_ajuste("voz", "a").unwrap();
        d.cambiar_ajuste("voz", "b").unwrap();
        assert_eq!(d.ajuste("voz").unwrap().as_deref(), Some("b"));
    }

    #[test]
    fn se_conserva_al_reabrir() {
        let ruta = std::env::temp_dir().join(format!("ingles-prueba-{}.db", std::process::id()));
        Datos::abrir(&ruta).unwrap().guardar_error("a", "b").unwrap();
        let n = Datos::abrir(&ruta).unwrap().pendientes(5).unwrap().len();
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(n, 1);
    }
}
