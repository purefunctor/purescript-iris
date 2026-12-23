module Main where

import Safe.Coerce (coerce)

newtype Rec a = Rec (Array (Rec a))

test :: Rec Int -> Rec String
test = coerce
