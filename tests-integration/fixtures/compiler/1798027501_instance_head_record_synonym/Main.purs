module Main where

type Labelled = (x :: Int)
type Person = Record Labelled

data Box a = Box a

class Applied a
class Aliased a
class Inside a
class Argument a

instance Applied (Record Labelled)
instance Aliased Person
instance Inside (Box Person)
instance Argument (Person -> Int)
