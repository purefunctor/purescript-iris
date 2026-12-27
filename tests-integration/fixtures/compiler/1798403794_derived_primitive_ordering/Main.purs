module Main where

import Prelude

import Keys (Flag, Key, ReverseKey)

after :: Key -> Key -> Boolean
after left right = left > right

before :: Flag -> Flag -> Boolean
before left right = left < right

earlier :: Key -> Key -> Key
earlier left right = min left right

afterDescending :: ReverseKey -> ReverseKey -> Boolean
afterDescending left right = left > right
