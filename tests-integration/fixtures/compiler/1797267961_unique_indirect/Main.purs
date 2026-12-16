module Main where

import Iris.Unique (Key, class Unique, unique)

class Tagged a where
  tag :: Key a

instance Unique a => Tagged a where
  tag = unique

key :: Key Int
key = tag

pairUp :: Unique Int => Tagged Int => { left :: Key Int, right :: Key Int }
pairUp = { left: unique, right: tag }

pair :: { left :: Key Int, right :: Key Int }
pair = pairUp
