CREATE TABLE autores (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE libros (
    id         INTEGER PRIMARY KEY,
    titulo     TEXT    NOT NULL,
    autor_id   INTEGER NOT NULL REFERENCES autores (id),
    ano        INTEGER NOT NULL,
    ejemplares INTEGER NOT NULL CHECK (ejemplares > 0)
) STRICT;

CREATE TABLE socios (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE,
    correo TEXT
) STRICT;

CREATE TABLE prestamos (
    id       INTEGER PRIMARY KEY,
    libro_id INTEGER NOT NULL REFERENCES libros (id),
    socio_id INTEGER NOT NULL REFERENCES socios (id),
    desde    TEXT    NOT NULL,
    devuelto TEXT
) STRICT;

INSERT INTO autores (nombre) VALUES ('Unamuno'), ('Laforet'), ('Cela'), ('Matute');

INSERT INTO libros (titulo, autor_id, ano, ejemplares) VALUES
    ('Niebla', 1, 1914, 2),
    ('San Manuel Bueno, mártir', 1, 1931, 1),
    ('Nada', 2, 1945, 3),
    ('La colmena', 3, 1951, 1);

INSERT INTO socios (nombre, correo) VALUES
    ('Ana', 'ana@ejemplo.es'), ('Luis', NULL), ('Marta', 'marta@ejemplo.es');

INSERT INTO prestamos (libro_id, socio_id, desde, devuelto) VALUES
    (1, 1, '2026-03-02', '2026-03-16'),
    (3, 1, '2026-03-16', NULL),
    (1, 2, '2026-03-20', NULL),
    (4, 2, '2026-03-21', '2026-03-22');
