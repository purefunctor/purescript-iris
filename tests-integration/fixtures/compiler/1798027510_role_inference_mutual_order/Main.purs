module Main where

foreign import data Nominal :: Type -> Type

data SourceLast1 a b = SourceLast1 (SourceLast2 b a)

data SourceLast2 a b = SourceLast2 (SourceLast1 a b) (Nominal a)

data SourceFirst2 a b = SourceFirst2 (SourceFirst1 a b) (Nominal a)

data SourceFirst1 a b = SourceFirst1 (SourceFirst2 b a)

data Phantom1 a = Phantom1 (Phantom2 a)

data Phantom2 a = Phantom2 (Phantom1 a)
