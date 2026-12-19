module Main where

import Cache (Cache)
import Iris.Effect (type (&), Services)

data Box :: Services -> Type
data Box services = Box

data Database = Database

data Logger = Logger

missing :: Box (Database & Logger)
missing = (Box :: Box Database)

argument :: Box (Cache Int)
argument = (Box :: Box (Cache String))

conflicting :: Box (Cache Int & Cache String)
conflicting = Box

unnamed :: forall (a :: Type). Box a
unnamed = Box

function :: Box (Int -> Int)
function = Box

tails :: forall r s. Box (r & s)
tails = Box

kinded :: Box (Database & Array)
kinded = Box
