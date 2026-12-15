module Main where

import Iris.Unique (Key, unique)

first :: Key Int
first = (\x -> x) unique
