module Main where

import Library (Inferred, SameKind)
import Safe.Coerce (coerce)

data Wrapped a = Wrapped (Inferred a)

data Phantom a = Phantom (SameKind a a)

direct :: Inferred Int -> Inferred Array
direct = coerce

wrapped :: Wrapped Int -> Wrapped Array
wrapped = coerce

phantom :: Phantom Int -> Phantom Array
phantom = coerce
