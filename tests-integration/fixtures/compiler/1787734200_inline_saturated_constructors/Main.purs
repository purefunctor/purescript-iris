module Main where

import Library (External(..))

data Local a b = Local a b

data Empty = Empty

local :: Local Int String
local = Local 1 "local"

partial :: forall a. a -> Local Int a
partial = Local 2

repeated :: (Int -> Int) -> Array (Local Int Int)
repeated f = [ Local (f 3) (f 4), Local (f 3) (f 4), Local (f 5) (f 6) ]

records :: (Int -> Int) -> Array { previous :: Int, current :: Int }
records f =
  [ { previous: f 1, current: f 2 }
  , { previous: f 1, current: f 2 }
  , { previous: f 3, current: f 4 }
  , { previous: f 5, current: f 6 }
  , { current: f 7, previous: f 8 }
  ]

foreign import duringInitialization :: Local Int Int

empty :: Empty
empty = Empty

external :: External String
external = External "external"
