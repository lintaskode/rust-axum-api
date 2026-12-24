CREATE TABLE pengeluaran (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kategori   TEXT        NOT NULL,
    jumlah     BIGINT      NOT NULL CHECK (jumlah > 0),
    keterangan TEXT        NOT NULL,
    dibuat     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX pengeluaran_kategori_idx ON pengeluaran (kategori);
