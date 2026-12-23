module Main where

type ForeignKind = Foreign

foreign import data Foreign :: ForeignKind

type DataKind = Data

data Data :: DataKind
data Data = Data

type SynonymKind = Synonym

type Synonym :: SynonymKind
type Synonym = Type

x :: ForeignKind -> DataKind -> SynonymKind -> Int
x _ _ _ = 0
