module Keys where

import Iris.Unique (Key, unique)

first :: Key Int
first = unique @Int

second :: Key Int
second = (unique :: Key Int)

third = unique @Int
fourth = unique @Int
