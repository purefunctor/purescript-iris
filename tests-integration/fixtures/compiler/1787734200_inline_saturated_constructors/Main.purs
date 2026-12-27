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

foreign import duringInitialization :: Local Int Int

empty :: Empty
empty = Empty

external :: External String
external = External "external"
