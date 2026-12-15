module Main where

import Iris.Unique (Key, class Unique, unique)

both :: Unique Int => Unique String => { left :: Key Int, right :: Key String }
both = { left: unique, right: unique }

ambiguous :: { left :: Key Int, right :: Key String }
ambiguous = both
