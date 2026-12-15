module Main where

import Iris.Unique (Key, class Unique, unique)

forward :: forall a. Unique a => { left :: Key a, right :: Key a }
forward = { left: unique, right: unique }

pair :: { left :: Key Int, right :: Key Int }
pair = forward

local :: { left :: Key Int, right :: Key Int }
local = make
  where
  make :: Unique Int => { left :: Key Int, right :: Key Int }
  make = { left: unique, right: unique }

newtype Getter = Getter (Int -> Key Int)

holder :: Getter
holder = make
  where
  make :: Unique Int => Getter
  make = Getter (\_ -> unique)

readKey :: Getter -> Int -> Key Int
readKey (Getter get) = get
