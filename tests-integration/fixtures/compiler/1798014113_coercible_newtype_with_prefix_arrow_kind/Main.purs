module Main where

import Safe.Coerce (coerce)

newtype Wrap :: (->) Type Type
newtype Wrap a = Wrap a

unwrap :: Wrap Int -> Int
unwrap = coerce
