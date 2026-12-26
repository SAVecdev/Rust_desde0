-- Se guarda la huella del token, nunca el token.
CREATE TABLE sesiones (
    huella   BLOB    PRIMARY KEY,
    socio_id INTEGER NOT NULL REFERENCES socios (id) ON DELETE CASCADE,
    caduca   INTEGER NOT NULL
) STRICT;
