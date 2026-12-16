//! Who owns a process: the name for a user id, from /etc/passwd.

/// The name of the user with this id in the text of a passwd file; lines that are comments or malformed are skipped.
pub fn name_of(passwd: &str, uid: u32) -> Option<String> {
    passwd.lines().find_map(|line| {
        let mut f = line.split(':');
        let (name, _, id) = (f.next()?, f.next()?, f.next()?);
        (id.parse::<u32>().ok()? == uid && !name.is_empty()).then(|| name.to_string())
    })
}

/// The owner to show: the user's name, or the bare number when the system does not know it (a container, a deleted user).
pub fn owner(uid: u32) -> String {
    std::fs::read_to_string("/etc/passwd")
        .ok()
        .and_then(|text| name_of(&text, uid))
        .unwrap_or_else(|| uid.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWD: &str =
        "root:x:0:0:root:/root:/bin/bash\n# a comment\nbroken line\nmceron:x:1000:1000:M:/home/mceron:/bin/bash\n";

    #[test]
    fn name_of_finds_the_user_id() {
        assert_eq!(name_of(PASSWD, 0).as_deref(), Some("root"));
        assert_eq!(name_of(PASSWD, 1000).as_deref(), Some("mceron"));
    }

    #[test]
    fn name_of_unknown_or_malformed_is_none() {
        assert_eq!(name_of(PASSWD, 4242), None);
        assert_eq!(name_of("", 0), None);
        assert_eq!(name_of("x:x:notanumber:0", 0), None);
    }

    #[test]
    fn owner_falls_back_to_the_number() {
        assert_eq!(owner(u32::MAX - 1), (u32::MAX - 1).to_string());
    }
}
