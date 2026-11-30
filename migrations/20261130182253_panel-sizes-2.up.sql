BEGIN;

ALTER TABLE Panels RENAME TO Panels_old;

ALTER TABLE Panels_old
RENAME CONSTRAINT Comic_panel_fk TO Comic_panel_old_fk;

ALTER TABLE Panels_old
RENAME CONSTRAINT Panels_bytes_original_ck TO Panels_old_bytes_original_ck;

ALTER TABLE Panels_old
RENAME CONSTRAINT Panels_bytes_compressed_ck TO Panels_old_bytes_compressed_ck;

ALTER TABLE Panels_old
RENAME CONSTRAINT Panels_pk TO Panels_old_pk;

CREATE TABLE Panels (
	comic_id         integer     NOT NULL,
	number           decimal     NOT NULL,
	width            integer     NOT NULL,
	height           integer     NOT NULL,
	revision         integer     NOT NULL DEFAULT 1,
	bytes_original   integer     NOT NULL,
	bytes_compressed integer     NOT NULL,
	date_modified    timestamptz NOT NULL DEFAULT now(),
	date_created     timestamptz NOT NULL DEFAULT now(),

	CONSTRAINT Comic_panel_fk FOREIGN KEY (comic_id)
		REFERENCES Comics (id) ON DELETE CASCADE,

	CONSTRAINT Panels_bytes_original_ck
		CHECK (bytes_original > 0),

	CONSTRAINT Panels_bytes_compressed_ck
		CHECK (bytes_compressed > 0),

	CONSTRAINT Panels_pk PRIMARY KEY (comic_id, number)
);

INSERT INTO Panels (
	comic_id, number, width, height, revision, bytes_original,
	bytes_compressed, date_modified, date_created
)
SELECT
	comic_id, number, width, height, revision, bytes_original,
	bytes_compressed, date_modified, date_created
FROM Panels_old
WHERE
	width IS NOT NULL
	AND height IS NOT NULL;

DROP TABLE Panels_old;

COMMIT;
