use std::collections::{HashMap, HashSet};

fn main() {
    aoc::run(2015, 9, part_one, part_two);
}

fn part_one(input: &str) -> u64 {
    let distances = parse_distances(input);
    let cities = cities(&distances);

    routes(&cities)
        .iter()
        .map(|route| route_distance(route, &distances).expect("missing distance"))
        .min()
        .expect("no routes")
}

fn part_two(input: &str) -> u64 {
    let distances = parse_distances(input);
    let cities = cities(&distances);

    routes(&cities)
        .iter()
        .map(|route| route_distance(route, &distances).expect("missing distance"))
        .max()
        .expect("no routes")
}

fn parse_distances(input: &str) -> HashMap<(&str, &str), u64> {
    input
        .lines()
        .map(parse_leg)
        .flat_map(|(a, b, distance)| [((a, b), distance), ((b, a), distance)])
        .collect()
}

fn parse_leg(line: &str) -> (&str, &str, u64) {
    let (pair, distance) = line.split_once(" = ").expect("leg should have a distance");
    let (a, b) = pair.split_once(" to ").expect("leg should have two cities");
    let distance = distance.parse().expect("distance should be a number");
    (a, b, distance)
}

fn cities<'a>(distances: &HashMap<(&'a str, &'a str), u64>) -> HashSet<&'a str> {
    distances.keys().map(|&(city, _)| city).collect()
}

fn routes<'a>(cities: &HashSet<&'a str>) -> Vec<Vec<&'a str>> {
    let mut routes = Vec::new();
    visit(cities, &mut Vec::new(), &mut routes);
    routes
}

fn visit<'a>(cities: &HashSet<&'a str>, route: &mut Vec<&'a str>, routes: &mut Vec<Vec<&'a str>>) {
    if cities.len() == route.len() {
        routes.push(route.clone());
        return;
    }
    for city in cities {
        if route.contains(city) {
            continue;
        }
        route.push(city);
        visit(cities, route, routes);
        route.pop();
    }
}

fn route_distance(route: &[&str], distances: &HashMap<(&str, &str), u64>) -> Option<u64> {
    route
        .array_windows()
        .map(|[a, b]| distances.get(&(a, b)))
        .sum()
}
