CREATE TABLE libros (
    id         INTEGER PRIMARY KEY,
    titulo     TEXT    NOT NULL CHECK (length(titulo) BETWEEN 1 AND 200),
    autor      TEXT    NOT NULL CHECK (length(autor) BETWEEN 1 AND 200),
    ejemplares INTEGER NOT NULL CHECK (ejemplares > 0),
    UNIQUE (titulo, autor)
) STRICT;

CREATE TABLE socios (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE COLLATE NOCASE,
    clave  TEXT NOT NULL,
    papel  TEXT NOT NULL CHECK (papel IN ('socio', 'bibliotecario'))
) STRICT;

CREATE TABLE prestamos (
    id       INTEGER PRIMARY KEY,
    libro_id INTEGER NOT NULL REFERENCES libros (id),
    socio_id INTEGER NOT NULL REFERENCES socios (id),
    desde    INTEGER NOT NULL,
    devuelto INTEGER
) STRICT;

-- Nadie puede tener dos veces el mismo libro sin devolver.
CREATE UNIQUE INDEX prestamos_vivos ON prestamos (libro_id, socio_id) WHERE devuelto IS NULL;
CREATE INDEX prestamos_por_socio ON prestamos (socio_id);
