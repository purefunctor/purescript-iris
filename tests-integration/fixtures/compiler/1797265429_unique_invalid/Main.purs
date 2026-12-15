module Main where

import Iris.Unique (Key, class Unique, unique)

nested :: { key :: Key Int }
nested = { key: unique }

multiple :: { left :: Key Int, right :: Key Int }
multiple = { left: unique, right: unique }

choose :: Unique Int => Key Int -> Key Int
choose _ = unique

mixed :: Key Int
mixed = choose unique
