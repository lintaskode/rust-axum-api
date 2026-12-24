CREATE TABLE pengguna (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      TEXT        NOT NULL UNIQUE,
    password_hash TEXT        NOT NULL,
    dibuat        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE sesi (
    token_hash       BYTEA       PRIMARY KEY,
    pengguna_id      BIGINT      NOT NULL REFERENCES pengguna (id) ON DELETE CASCADE,
    kedaluwarsa      TIMESTAMPTZ NOT NULL,
    terakhir_dipakai TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX sesi_pengguna_idx ON sesi (pengguna_id);

-- Tabel pengeluaran dianggap masih kosong. Kalau sudah berisi data,
-- kolom NOT NULL tanpa nilai bawaan akan ditolak PostgreSQL.
ALTER TABLE pengeluaran
    ADD COLUMN pengguna_id BIGINT NOT NULL REFERENCES pengguna (id) ON DELETE CASCADE;

CREATE INDEX pengeluaran_pengguna_idx ON pengeluaran (pengguna_id, id DESC);
