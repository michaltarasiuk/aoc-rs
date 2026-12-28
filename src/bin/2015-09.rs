use std::collections::{HashMap, HashSet};

fn main() {
    aoc::run(2015, 9, part_one, part_two);
}

fn part_one(input: &str) -> u64 {
    let distances: HashMap<_, _> = input
        .lines()
        .map(|line| parse_leg(line).expect("invalid leg"))
        .flat_map(|(a, b, distance)| [((a, b), distance), ((b, a), distance)])
        .collect();

    let cities: Vec<_> = distances.keys().map(|&(city, _)| city).collect();
    let cities: HashSet<_> = cities.into_iter().collect();

    routes(&cities)
        .iter()
        .map(|route| route_distance(route, &distances).expect("missing distance"))
        .min()
        .expect("no routes")
}

fn part_two(_input: &str) -> u64 {
    todo!()
}

fn parse_leg(line: &str) -> Option<(&str, &str, u64)> {
    let (pair, distance) = line.split_once(" = ")?;
    let (a, b) = pair.split_once(" to ")?;
    Some((a, b, distance.parse().ok()?))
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
