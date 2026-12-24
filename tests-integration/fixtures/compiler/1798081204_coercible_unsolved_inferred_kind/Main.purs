module Main where

import Safe.Coerce (coerce)

data Holder :: (forall k. k -> Type) -> Type
data Holder f = Holder (f Int)

data Tag :: (forall k. k -> Type) -> Type
data Tag f = Tag

newtype Inferred a = Inferred Int

holder :: Holder Inferred
holder = Holder (Inferred 1)

tag :: forall (f :: forall k. k -> Type). Holder f -> Tag f
tag _ = Tag

unsolved = tag (coerce holder)

solved :: Tag Inferred
solved = unsolved
