module Main where

import Prelude

import Opaque (opaque)

newtype Label = Label Int

instance Show Label where
  show (Label n) = "#" <> show n

rendered :: Array String
rendered =
  [ show 42
  , show 42.0
  , show 1.25
  , show 'π'
  , show "hi"
  , show "\x01\x33"
  , show [ "one", "two" ]
  , show [ Label 7, Label 8 ]
  , opaque
  ]

dynamic :: (Int -> Int) -> String
dynamic read = show [ read 3, 2, read 5 ]

discard :: (Int -> Int) -> String
discard read = show (let _ = read 9 in 4)
