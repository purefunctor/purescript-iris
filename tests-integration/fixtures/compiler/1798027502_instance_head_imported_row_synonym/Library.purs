module Library (Exported, Field, Hidden) where

type Hidden = (x :: Int)
type Exported = Hidden
type Field a = (x :: a)
