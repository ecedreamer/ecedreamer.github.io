pub struct Article {
    pub title: &'static str,
    pub date: &'static str,
    pub date_time: &'static str,
    pub url: &'static str,
}

pub const ARTICLES: &[Article] = &[
    Article {
        title: "Applying the Open-Closed principle of software design using Strategy Design Pattern",
        date: "Jan 18, 2024",
        date_time: "2024-01-18",
        url: "https://www.linkedin.com/pulse/applying-open-closed-principle-software-design-using-strategy-dipak-tc6ec",
    },
    Article {
        title: "Writing Asynchronous Code in Python",
        date: "Dec 23, 2023",
        date_time: "2023-12-23",
        url: "https://www.linkedin.com/pulse/writing-asynchronous-code-python-dipak-niroula-bighc",
    },
    Article {
        title: "Dependency Inversion Principle",
        date: "Aug 27, 2023",
        date_time: "2023-08-27",
        url: "https://www.linkedin.com/pulse/dependency-inversion-principle-dipak-niroula",
    },
    Article {
        title: "Generator in Python with examples",
        date: "May 2, 2023",
        date_time: "2023-05-02",
        url: "https://www.linkedin.com/pulse/generator-python-examples-dipak-niroula",
    },
    Article {
        title: "Improving Code Flexibility and Maintainability with Wrapper Classes in Python",
        date: "Apr 16, 2023",
        date_time: "2023-04-16",
        url: "https://www.linkedin.com/pulse/improving-code-flexibility-maintainability-wrapper-classes-niroula",
    },
    Article {
        title: "Lambda Function in Python",
        date: "Apr 3, 2023",
        date_time: "2023-04-03",
        url: "https://www.linkedin.com/pulse/lambda-function-python-dipak-niroula",
    },
    Article {
        title: "Decorators in Python by my examples and ChatGPT explanation",
        date: "Mar 20, 2023",
        date_time: "2023-03-20",
        url: "https://www.linkedin.com/pulse/decorators-python-my-examples-chatgpt-explanation-dipak-niroula",
    },
];
