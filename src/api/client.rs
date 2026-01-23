use anyhow::Result;
use reqwest::{Client, Method, RequestBuilder, Response};
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;

use crate::config::Credentials;
use crate::models::Paginated;

use super::error::{ApiError, ApiResult};

/// Bitbucket API client
#[derive(Clone)]
pub struct BitbucketClient {
    client: Client,
    base_url: String,
    credentials: Credentials,
}

impl BitbucketClient {
    /// Create a new Bitbucket client
    pub fn new(base_url: &str, credentials: Credentials) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("bitbucket-cli/0.1.0")
            .build()?;

        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            credentials,
        })
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Build a request with authentication
    fn build_request(&self, method: Method, endpoint: &str) -> RequestBuilder {
        let url = if endpoint.starts_with("http") {
            endpoint.to_string()
        } else {
            format!("{}{}", self.base_url, endpoint)
        };

        self.client
            .request(method, &url)
            .header("Authorization", self.credentials.get_auth_header())
            .header("Accept", "application/json")
    }

    /// Execute a request and return the response
    async fn execute(&self, request: RequestBuilder) -> ApiResult<Response> {
        let response = request.send().await?;

        if response.status().is_success() {
            Ok(response)
        } else {
            Err(ApiError::from_response(response).await)
        }
    }

    /// GET request returning JSON
    pub async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> ApiResult<T> {
        let request = self.build_request(Method::GET, endpoint);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// GET request with query parameters
    pub async fn get_with_params<T, P>(&self, endpoint: &str, params: &P) -> ApiResult<T>
    where
        T: DeserializeOwned,
        P: Serialize + ?Sized,
    {
        let request = self.build_request(Method::GET, endpoint).query(params);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// GET request returning raw text (for diffs, logs, etc.)
    pub async fn get_text(&self, endpoint: &str) -> ApiResult<String> {
        let request = self.build_request(Method::GET, endpoint);
        let response = self.execute(request).await?;
        let text = response.text().await?;
        Ok(text)
    }

    /// GET request returning raw bytes (for downloads)
    pub async fn get_bytes(&self, endpoint: &str) -> ApiResult<Vec<u8>> {
        let request = self.build_request(Method::GET, endpoint);
        let response = self.execute(request).await?;
        let bytes = response.bytes().await?.to_vec();
        Ok(bytes)
    }

    /// POST request with JSON body
    pub async fn post<T, B>(&self, endpoint: &str, body: &B) -> ApiResult<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let request = self
            .build_request(Method::POST, endpoint)
            .header("Content-Type", "application/json")
            .json(body);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// POST request without response body
    pub async fn post_no_response<B>(&self, endpoint: &str, body: &B) -> ApiResult<()>
    where
        B: Serialize + ?Sized,
    {
        let request = self
            .build_request(Method::POST, endpoint)
            .header("Content-Type", "application/json")
            .json(body);
        self.execute(request).await?;
        Ok(())
    }

    /// POST request without body
    pub async fn post_empty<T>(&self, endpoint: &str) -> ApiResult<T>
    where
        T: DeserializeOwned,
    {
        let request = self.build_request(Method::POST, endpoint);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// POST request without body, no response
    pub async fn post_empty_no_response(&self, endpoint: &str) -> ApiResult<()> {
        let request = self.build_request(Method::POST, endpoint);
        self.execute(request).await?;
        Ok(())
    }

    /// PUT request with JSON body
    pub async fn put<T, B>(&self, endpoint: &str, body: &B) -> ApiResult<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let request = self
            .build_request(Method::PUT, endpoint)
            .header("Content-Type", "application/json")
            .json(body);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// PUT request without response body
    pub async fn put_no_response<B>(&self, endpoint: &str, body: &B) -> ApiResult<()>
    where
        B: Serialize + ?Sized,
    {
        let request = self
            .build_request(Method::PUT, endpoint)
            .header("Content-Type", "application/json")
            .json(body);
        self.execute(request).await?;
        Ok(())
    }

    /// PATCH request with JSON body
    pub async fn patch<T, B>(&self, endpoint: &str, body: &B) -> ApiResult<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let request = self
            .build_request(Method::PATCH, endpoint)
            .header("Content-Type", "application/json")
            .json(body);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// DELETE request
    pub async fn delete(&self, endpoint: &str) -> ApiResult<()> {
        let request = self.build_request(Method::DELETE, endpoint);
        self.execute(request).await?;
        Ok(())
    }

    /// DELETE request with response
    pub async fn delete_with_response<T: DeserializeOwned>(&self, endpoint: &str) -> ApiResult<T> {
        let request = self.build_request(Method::DELETE, endpoint);
        let response = self.execute(request).await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// Get all pages of a paginated response
    pub async fn get_all_pages<T: DeserializeOwned>(&self, endpoint: &str) -> ApiResult<Vec<T>> {
        let mut all_items = Vec::new();
        let mut next_url = Some(format!("{}{}", self.base_url, endpoint));

        while let Some(url) = next_url {
            let page: Paginated<T> = self.get(&url).await?;
            all_items.extend(page.values);
            next_url = page.next;
        }

        Ok(all_items)
    }

    /// Get all pages with query parameters
    pub async fn get_all_pages_with_params<T, P>(
        &self,
        endpoint: &str,
        params: &P,
    ) -> ApiResult<Vec<T>>
    where
        T: DeserializeOwned,
        P: Serialize + ?Sized,
    {
        // Build initial URL with params
        let initial_url = format!("{}{}", self.base_url, endpoint);
        let request = self.client.get(&initial_url).query(params);
        let url_with_params = request.build()?.url().to_string();

        let mut all_items = Vec::new();
        let mut next_url = Some(url_with_params);

        while let Some(url) = next_url {
            let page: Paginated<T> = self.get(&url).await?;
            all_items.extend(page.values);
            next_url = page.next;
        }

        Ok(all_items)
    }

    /// Get a single page of results
    pub async fn get_page<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        page: u32,
        page_len: u32,
    ) -> ApiResult<Paginated<T>> {
        let params = [("page", page.to_string()), ("pagelen", page_len.to_string())];
        self.get_with_params(endpoint, &params).await
    }

    /// Upload a file (multipart form)
    pub async fn upload_file(
        &self,
        endpoint: &str,
        file_name: &str,
        file_content: Vec<u8>,
    ) -> ApiResult<()> {
        let part = reqwest::multipart::Part::bytes(file_content).file_name(file_name.to_string());
        let form = reqwest::multipart::Form::new().part("files", part);

        let request = self.build_request(Method::POST, endpoint).multipart(form);
        self.execute(request).await?;
        Ok(())
    }

    /// Download a file
    pub async fn download_file(&self, url: &str) -> ApiResult<Vec<u8>> {
        self.get_bytes(url).await
    }

    // ========================================
    // Repository endpoints
    // ========================================

    /// List repositories in a workspace
    pub async fn list_repositories(
        &self,
        workspace: &str,
        page: Option<u32>,
        page_len: Option<u32>,
        query: Option<&str>,
        sort: Option<&str>,
    ) -> ApiResult<Paginated<crate::models::Repository>> {
        let endpoint = format!("/repositories/{}", workspace);
        let mut params = Vec::new();

        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }
        if let Some(q) = query {
            params.push(("q", q.to_string()));
        }
        if let Some(s) = sort {
            params.push(("sort", s.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a repository
    pub async fn get_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<crate::models::Repository> {
        let endpoint = format!("/repositories/{}/{}", workspace, repo_slug);
        self.get(&endpoint).await
    }

    /// Create a repository
    pub async fn create_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateRepository,
    ) -> ApiResult<crate::models::Repository> {
        let endpoint = format!("/repositories/{}/{}", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Delete a repository
    pub async fn delete_repository(&self, workspace: &str, repo_slug: &str) -> ApiResult<()> {
        let endpoint = format!("/repositories/{}/{}", workspace, repo_slug);
        self.delete(&endpoint).await
    }

    /// Fork a repository
    pub async fn fork_repository(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::ForkRepository,
    ) -> ApiResult<crate::models::Repository> {
        let endpoint = format!("/repositories/{}/{}/forks", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// List repository forks
    pub async fn list_forks(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::Repository>> {
        let endpoint = format!("/repositories/{}/{}/forks", workspace, repo_slug);
        self.get(&endpoint).await
    }

    // ========================================
    // Pull Request endpoints
    // ========================================

    /// List pull requests
    pub async fn list_pull_requests(
        &self,
        workspace: &str,
        repo_slug: &str,
        state: Option<&str>,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::PullRequest>> {
        let endpoint = format!("/repositories/{}/{}/pullrequests", workspace, repo_slug);
        let mut params = Vec::new();

        if let Some(s) = state {
            params.push(("state", s.to_string()));
        }
        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a pull request
    pub async fn get_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<crate::models::PullRequest> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}",
            workspace, repo_slug, pr_id
        );
        self.get(&endpoint).await
    }

    /// Create a pull request
    pub async fn create_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreatePullRequest,
    ) -> ApiResult<crate::models::PullRequest> {
        let endpoint = format!("/repositories/{}/{}/pullrequests", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Update a pull request
    pub async fn update_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
        request: &crate::models::UpdatePullRequest,
    ) -> ApiResult<crate::models::PullRequest> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}",
            workspace, repo_slug, pr_id
        );
        self.put(&endpoint, request).await
    }

    /// Merge a pull request
    pub async fn merge_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
        request: &crate::models::MergePullRequest,
    ) -> ApiResult<crate::models::PullRequest> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/merge",
            workspace, repo_slug, pr_id
        );
        self.post(&endpoint, request).await
    }

    /// Decline a pull request
    pub async fn decline_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<crate::models::PullRequest> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/decline",
            workspace, repo_slug, pr_id
        );
        self.post_empty(&endpoint).await
    }

    /// Approve a pull request
    pub async fn approve_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<crate::models::Participant> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/approve",
            workspace, repo_slug, pr_id
        );
        self.post_empty(&endpoint).await
    }

    /// Unapprove a pull request
    pub async fn unapprove_pull_request(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/approve",
            workspace, repo_slug, pr_id
        );
        self.delete(&endpoint).await
    }

    /// Request changes on a pull request
    pub async fn request_changes(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<crate::models::Participant> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/request-changes",
            workspace, repo_slug, pr_id
        );
        self.post_empty(&endpoint).await
    }

    /// Get pull request diff
    pub async fn get_pull_request_diff(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<String> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/diff",
            workspace, repo_slug, pr_id
        );
        self.get_text(&endpoint).await
    }

    /// Get pull request diffstat
    pub async fn get_pull_request_diffstat(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<Paginated<crate::models::DiffStat>> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/diffstat",
            workspace, repo_slug, pr_id
        );
        self.get(&endpoint).await
    }

    /// List pull request comments
    pub async fn list_pull_request_comments(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<Paginated<crate::models::PullRequestComment>> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/comments",
            workspace, repo_slug, pr_id
        );
        self.get(&endpoint).await
    }

    /// Create a pull request comment
    pub async fn create_pull_request_comment(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
        request: &crate::models::CreateComment,
    ) -> ApiResult<crate::models::PullRequestComment> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/comments",
            workspace, repo_slug, pr_id
        );
        self.post(&endpoint, request).await
    }

    /// Get pull request activity
    pub async fn get_pull_request_activity(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<Paginated<crate::models::PullRequestActivity>> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/activity",
            workspace, repo_slug, pr_id
        );
        self.get(&endpoint).await
    }

    /// List pull request commits
    pub async fn list_pull_request_commits(
        &self,
        workspace: &str,
        repo_slug: &str,
        pr_id: u64,
    ) -> ApiResult<Paginated<crate::models::Commit>> {
        let endpoint = format!(
            "/repositories/{}/{}/pullrequests/{}/commits",
            workspace, repo_slug, pr_id
        );
        self.get(&endpoint).await
    }

    // ========================================
    // Branch endpoints
    // ========================================

    /// List branches
    pub async fn list_branches(
        &self,
        workspace: &str,
        repo_slug: &str,
        query: Option<&str>,
        sort: Option<&str>,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::BranchInfo>> {
        let endpoint = format!("/repositories/{}/{}/refs/branches", workspace, repo_slug);
        let mut params = Vec::new();

        if let Some(q) = query {
            params.push(("q", q.to_string()));
        }
        if let Some(s) = sort {
            params.push(("sort", s.to_string()));
        }
        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a branch
    pub async fn get_branch(
        &self,
        workspace: &str,
        repo_slug: &str,
        branch_name: &str,
    ) -> ApiResult<crate::models::BranchInfo> {
        let endpoint = format!(
            "/repositories/{}/{}/refs/branches/{}",
            workspace, repo_slug, branch_name
        );
        self.get(&endpoint).await
    }

    /// Create a branch
    pub async fn create_branch(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateBranch,
    ) -> ApiResult<crate::models::BranchInfo> {
        let endpoint = format!("/repositories/{}/{}/refs/branches", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Delete a branch
    pub async fn delete_branch(
        &self,
        workspace: &str,
        repo_slug: &str,
        branch_name: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/refs/branches/{}",
            workspace, repo_slug, branch_name
        );
        self.delete(&endpoint).await
    }

    /// List tags
    pub async fn list_tags(
        &self,
        workspace: &str,
        repo_slug: &str,
        query: Option<&str>,
        sort: Option<&str>,
    ) -> ApiResult<Paginated<crate::models::Tag>> {
        let endpoint = format!("/repositories/{}/{}/refs/tags", workspace, repo_slug);
        let mut params = Vec::new();

        if let Some(q) = query {
            params.push(("q", q.to_string()));
        }
        if let Some(s) = sort {
            params.push(("sort", s.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Create a tag
    pub async fn create_tag(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateTag,
    ) -> ApiResult<crate::models::Tag> {
        let endpoint = format!("/repositories/{}/{}/refs/tags", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Delete a tag
    pub async fn delete_tag(
        &self,
        workspace: &str,
        repo_slug: &str,
        tag_name: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/refs/tags/{}",
            workspace, repo_slug, tag_name
        );
        self.delete(&endpoint).await
    }

    /// List branch restrictions
    pub async fn list_branch_restrictions(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::BranchRestriction>> {
        let endpoint = format!(
            "/repositories/{}/{}/branch-restrictions",
            workspace, repo_slug
        );
        self.get(&endpoint).await
    }

    /// Create branch restriction
    pub async fn create_branch_restriction(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateBranchRestriction,
    ) -> ApiResult<crate::models::BranchRestriction> {
        let endpoint = format!(
            "/repositories/{}/{}/branch-restrictions",
            workspace, repo_slug
        );
        self.post(&endpoint, request).await
    }

    /// Delete branch restriction
    pub async fn delete_branch_restriction(
        &self,
        workspace: &str,
        repo_slug: &str,
        restriction_id: u64,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/branch-restrictions/{}",
            workspace, repo_slug, restriction_id
        );
        self.delete(&endpoint).await
    }

    /// Get branching model
    pub async fn get_branching_model(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<crate::models::BranchingModel> {
        let endpoint = format!(
            "/repositories/{}/{}/branching-model",
            workspace, repo_slug
        );
        self.get(&endpoint).await
    }

    // ========================================
    // Commit endpoints
    // ========================================

    /// List commits
    pub async fn list_commits(
        &self,
        workspace: &str,
        repo_slug: &str,
        revision: Option<&str>,
        path: Option<&str>,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::Commit>> {
        let endpoint = match revision {
            Some(rev) => format!("/repositories/{}/{}/commits/{}", workspace, repo_slug, rev),
            None => format!("/repositories/{}/{}/commits", workspace, repo_slug),
        };

        let mut params = Vec::new();
        if let Some(p) = path {
            params.push(("path", p.to_string()));
        }
        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a commit
    pub async fn get_commit(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit_hash: &str,
    ) -> ApiResult<crate::models::Commit> {
        let endpoint = format!(
            "/repositories/{}/{}/commit/{}",
            workspace, repo_slug, commit_hash
        );
        self.get(&endpoint).await
    }

    /// Get commit diff
    pub async fn get_commit_diff(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit_hash: &str,
    ) -> ApiResult<String> {
        let endpoint = format!(
            "/repositories/{}/{}/diff/{}",
            workspace, repo_slug, commit_hash
        );
        self.get_text(&endpoint).await
    }

    /// Get diff between two commits
    pub async fn get_diff_between(
        &self,
        workspace: &str,
        repo_slug: &str,
        from: &str,
        to: &str,
    ) -> ApiResult<String> {
        let endpoint = format!(
            "/repositories/{}/{}/diff/{}..{}",
            workspace, repo_slug, from, to
        );
        self.get_text(&endpoint).await
    }

    /// List commit statuses
    pub async fn list_commit_statuses(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit_hash: &str,
    ) -> ApiResult<Paginated<crate::models::CommitStatus>> {
        let endpoint = format!(
            "/repositories/{}/{}/commit/{}/statuses",
            workspace, repo_slug, commit_hash
        );
        self.get(&endpoint).await
    }

    /// Create a commit status
    pub async fn create_commit_status(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit_hash: &str,
        request: &crate::models::CreateCommitStatus,
    ) -> ApiResult<crate::models::CommitStatus> {
        let endpoint = format!(
            "/repositories/{}/{}/commit/{}/statuses/build",
            workspace, repo_slug, commit_hash
        );
        self.post(&endpoint, request).await
    }

    // ========================================
    // Issue endpoints
    // ========================================

    /// List issues
    pub async fn list_issues(
        &self,
        workspace: &str,
        repo_slug: &str,
        query: Option<&str>,
        sort: Option<&str>,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::Issue>> {
        let endpoint = format!("/repositories/{}/{}/issues", workspace, repo_slug);
        let mut params = Vec::new();

        if let Some(q) = query {
            params.push(("q", q.to_string()));
        }
        if let Some(s) = sort {
            params.push(("sort", s.to_string()));
        }
        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get an issue
    pub async fn get_issue(
        &self,
        workspace: &str,
        repo_slug: &str,
        issue_id: u64,
    ) -> ApiResult<crate::models::Issue> {
        let endpoint = format!(
            "/repositories/{}/{}/issues/{}",
            workspace, repo_slug, issue_id
        );
        self.get(&endpoint).await
    }

    /// Create an issue
    pub async fn create_issue(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateIssue,
    ) -> ApiResult<crate::models::Issue> {
        let endpoint = format!("/repositories/{}/{}/issues", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Update an issue
    pub async fn update_issue(
        &self,
        workspace: &str,
        repo_slug: &str,
        issue_id: u64,
        request: &crate::models::UpdateIssue,
    ) -> ApiResult<crate::models::Issue> {
        let endpoint = format!(
            "/repositories/{}/{}/issues/{}",
            workspace, repo_slug, issue_id
        );
        self.put(&endpoint, request).await
    }

    /// Delete an issue
    pub async fn delete_issue(
        &self,
        workspace: &str,
        repo_slug: &str,
        issue_id: u64,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/issues/{}",
            workspace, repo_slug, issue_id
        );
        self.delete(&endpoint).await
    }

    /// List issue comments
    pub async fn list_issue_comments(
        &self,
        workspace: &str,
        repo_slug: &str,
        issue_id: u64,
    ) -> ApiResult<Paginated<crate::models::IssueComment>> {
        let endpoint = format!(
            "/repositories/{}/{}/issues/{}/comments",
            workspace, repo_slug, issue_id
        );
        self.get(&endpoint).await
    }

    /// Create an issue comment
    pub async fn create_issue_comment(
        &self,
        workspace: &str,
        repo_slug: &str,
        issue_id: u64,
        request: &crate::models::CreateIssueComment,
    ) -> ApiResult<crate::models::IssueComment> {
        let endpoint = format!(
            "/repositories/{}/{}/issues/{}/comments",
            workspace, repo_slug, issue_id
        );
        self.post(&endpoint, request).await
    }

    // ========================================
    // Pipeline endpoints
    // ========================================

    /// List pipelines
    pub async fn list_pipelines(
        &self,
        workspace: &str,
        repo_slug: &str,
        sort: Option<&str>,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::Pipeline>> {
        let endpoint = format!("/repositories/{}/{}/pipelines", workspace, repo_slug);
        let mut params = Vec::new();

        if let Some(s) = sort {
            params.push(("sort", s.to_string()));
        }
        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a pipeline
    pub async fn get_pipeline(
        &self,
        workspace: &str,
        repo_slug: &str,
        pipeline_uuid: &str,
    ) -> ApiResult<crate::models::Pipeline> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines/{}",
            workspace, repo_slug, pipeline_uuid
        );
        self.get(&endpoint).await
    }

    /// Trigger a pipeline
    pub async fn trigger_pipeline(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::TriggerPipeline,
    ) -> ApiResult<crate::models::Pipeline> {
        let endpoint = format!("/repositories/{}/{}/pipelines", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Stop a pipeline
    pub async fn stop_pipeline(
        &self,
        workspace: &str,
        repo_slug: &str,
        pipeline_uuid: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines/{}/stopPipeline",
            workspace, repo_slug, pipeline_uuid
        );
        self.post_empty_no_response(&endpoint).await
    }

    /// List pipeline steps
    pub async fn list_pipeline_steps(
        &self,
        workspace: &str,
        repo_slug: &str,
        pipeline_uuid: &str,
    ) -> ApiResult<Paginated<crate::models::PipelineStep>> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines/{}/steps",
            workspace, repo_slug, pipeline_uuid
        );
        self.get(&endpoint).await
    }

    /// Get pipeline step log
    pub async fn get_pipeline_step_log(
        &self,
        workspace: &str,
        repo_slug: &str,
        pipeline_uuid: &str,
        step_uuid: &str,
    ) -> ApiResult<String> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines/{}/steps/{}/log",
            workspace, repo_slug, pipeline_uuid, step_uuid
        );
        self.get_text(&endpoint).await
    }

    /// Get pipeline configuration
    pub async fn get_pipeline_config(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<crate::models::PipelineConfig> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines_config",
            workspace, repo_slug
        );
        self.get(&endpoint).await
    }

    /// Update pipeline configuration
    pub async fn update_pipeline_config(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::UpdatePipelineConfig,
    ) -> ApiResult<crate::models::PipelineConfig> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines_config",
            workspace, repo_slug
        );
        self.put(&endpoint, request).await
    }

    // ========================================
    // Workspace endpoints
    // ========================================

    /// List workspaces
    pub async fn list_workspaces(
        &self,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::WorkspaceDetails>> {
        let endpoint = "/workspaces";
        let mut params = Vec::new();

        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(endpoint).await
        } else {
            self.get_with_params(endpoint, &params).await
        }
    }

    /// Get a workspace
    pub async fn get_workspace(
        &self,
        workspace: &str,
    ) -> ApiResult<crate::models::WorkspaceDetails> {
        let endpoint = format!("/workspaces/{}", workspace);
        self.get(&endpoint).await
    }

    /// List workspace members
    pub async fn list_workspace_members(
        &self,
        workspace: &str,
    ) -> ApiResult<Paginated<crate::models::WorkspaceMembership>> {
        let endpoint = format!("/workspaces/{}/members", workspace);
        self.get(&endpoint).await
    }

    /// List projects in a workspace
    pub async fn list_projects(
        &self,
        workspace: &str,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<Paginated<crate::models::ProjectDetails>> {
        let endpoint = format!("/workspaces/{}/projects", workspace);
        let mut params = Vec::new();

        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    /// Get a project
    pub async fn get_project(
        &self,
        workspace: &str,
        project_key: &str,
    ) -> ApiResult<crate::models::ProjectDetails> {
        let endpoint = format!("/workspaces/{}/projects/{}", workspace, project_key);
        self.get(&endpoint).await
    }

    /// Create a project
    pub async fn create_project(
        &self,
        workspace: &str,
        request: &crate::models::CreateProject,
    ) -> ApiResult<crate::models::ProjectDetails> {
        let endpoint = format!("/workspaces/{}/projects", workspace);
        self.post(&endpoint, request).await
    }

    /// Update a project
    pub async fn update_project(
        &self,
        workspace: &str,
        project_key: &str,
        request: &crate::models::UpdateProject,
    ) -> ApiResult<crate::models::ProjectDetails> {
        let endpoint = format!("/workspaces/{}/projects/{}", workspace, project_key);
        self.put(&endpoint, request).await
    }

    /// Delete a project
    pub async fn delete_project(&self, workspace: &str, project_key: &str) -> ApiResult<()> {
        let endpoint = format!("/workspaces/{}/projects/{}", workspace, project_key);
        self.delete(&endpoint).await
    }

    // ========================================
    // User endpoints
    // ========================================

    /// Get current user
    pub async fn get_current_user(&self) -> ApiResult<crate::models::User> {
        self.get("/user").await
    }

    /// List user emails
    pub async fn list_user_emails(&self) -> ApiResult<Paginated<crate::models::Email>> {
        self.get("/user/emails").await
    }

    /// List SSH keys
    pub async fn list_ssh_keys(&self) -> ApiResult<Paginated<crate::models::SshKey>> {
        self.get("/user/ssh-keys").await
    }

    // ========================================
    // Webhook endpoints
    // ========================================

    /// List repository webhooks
    pub async fn list_webhooks(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::Webhook>> {
        let endpoint = format!("/repositories/{}/{}/hooks", workspace, repo_slug);
        self.get(&endpoint).await
    }

    /// Get a webhook
    pub async fn get_webhook(
        &self,
        workspace: &str,
        repo_slug: &str,
        webhook_uuid: &str,
    ) -> ApiResult<crate::models::Webhook> {
        let endpoint = format!(
            "/repositories/{}/{}/hooks/{}",
            workspace, repo_slug, webhook_uuid
        );
        self.get(&endpoint).await
    }

    /// Create a webhook
    pub async fn create_webhook(
        &self,
        workspace: &str,
        repo_slug: &str,
        request: &crate::models::CreateWebhook,
    ) -> ApiResult<crate::models::Webhook> {
        let endpoint = format!("/repositories/{}/{}/hooks", workspace, repo_slug);
        self.post(&endpoint, request).await
    }

    /// Update a webhook
    pub async fn update_webhook(
        &self,
        workspace: &str,
        repo_slug: &str,
        webhook_uuid: &str,
        request: &crate::models::UpdateWebhook,
    ) -> ApiResult<crate::models::Webhook> {
        let endpoint = format!(
            "/repositories/{}/{}/hooks/{}",
            workspace, repo_slug, webhook_uuid
        );
        self.put(&endpoint, request).await
    }

    /// Delete a webhook
    pub async fn delete_webhook(
        &self,
        workspace: &str,
        repo_slug: &str,
        webhook_uuid: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/hooks/{}",
            workspace, repo_slug, webhook_uuid
        );
        self.delete(&endpoint).await
    }

    // ========================================
    // Source/File endpoints
    // ========================================

    /// List files in a directory
    pub async fn list_files(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit: &str,
        path: &str,
    ) -> ApiResult<Paginated<crate::models::TreeEntry>> {
        let endpoint = format!(
            "/repositories/{}/{}/src/{}/{}",
            workspace, repo_slug, commit, path
        );
        let params = [("format", "meta")];
        self.get_with_params(&endpoint, &params).await
    }

    /// Get file content
    pub async fn get_file_content(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit: &str,
        path: &str,
    ) -> ApiResult<String> {
        let endpoint = format!(
            "/repositories/{}/{}/src/{}/{}",
            workspace, repo_slug, commit, path
        );
        self.get_text(&endpoint).await
    }

    /// Get raw file content (bytes)
    pub async fn get_file_raw(
        &self,
        workspace: &str,
        repo_slug: &str,
        commit: &str,
        path: &str,
    ) -> ApiResult<Vec<u8>> {
        let endpoint = format!(
            "/repositories/{}/{}/src/{}/{}",
            workspace, repo_slug, commit, path
        );
        self.get_bytes(&endpoint).await
    }

    // ========================================
    // Downloads endpoints
    // ========================================

    /// List downloads
    pub async fn list_downloads(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::Download>> {
        let endpoint = format!("/repositories/{}/{}/downloads", workspace, repo_slug);
        self.get(&endpoint).await
    }

    /// Upload a download
    pub async fn upload_download(
        &self,
        workspace: &str,
        repo_slug: &str,
        file_name: &str,
        file_content: Vec<u8>,
    ) -> ApiResult<()> {
        let endpoint = format!("/repositories/{}/{}/downloads", workspace, repo_slug);
        self.upload_file(&endpoint, file_name, file_content).await
    }

    /// Delete a download
    pub async fn delete_download(
        &self,
        workspace: &str,
        repo_slug: &str,
        filename: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/downloads/{}",
            workspace, repo_slug, filename
        );
        self.delete(&endpoint).await
    }

    // ========================================
    // Default Reviewers endpoints
    // ========================================

    /// List default reviewers
    pub async fn list_default_reviewers(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::User>> {
        let endpoint = format!(
            "/repositories/{}/{}/default-reviewers",
            workspace, repo_slug
        );
        self.get(&endpoint).await
    }

    /// Add default reviewer
    pub async fn add_default_reviewer(
        &self,
        workspace: &str,
        repo_slug: &str,
        user_uuid: &str,
    ) -> ApiResult<crate::models::User> {
        let endpoint = format!(
            "/repositories/{}/{}/default-reviewers/{}",
            workspace, repo_slug, user_uuid
        );
        self.put(&endpoint, &serde_json::json!({})).await
    }

    /// Remove default reviewer
    pub async fn remove_default_reviewer(
        &self,
        workspace: &str,
        repo_slug: &str,
        user_uuid: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/default-reviewers/{}",
            workspace, repo_slug, user_uuid
        );
        self.delete(&endpoint).await
    }

    // ========================================
    // Search endpoint
    // ========================================

    /// Search code in workspace
    pub async fn search_code(
        &self,
        workspace: &str,
        query: &str,
        page: Option<u32>,
        page_len: Option<u32>,
    ) -> ApiResult<crate::models::SearchResult> {
        let endpoint = format!("/workspaces/{}/search/code", workspace);
        let mut params = vec![("search_query", query.to_string())];

        if let Some(p) = page {
            params.push(("page", p.to_string()));
        }
        if let Some(pl) = page_len {
            params.push(("pagelen", pl.to_string()));
        }

        self.get_with_params(&endpoint, &params).await
    }

    // ========================================
    // Deploy Keys endpoints
    // ========================================

    /// List deploy keys
    pub async fn list_deploy_keys(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::DeployKey>> {
        let endpoint = format!("/repositories/{}/{}/deploy-keys", workspace, repo_slug);
        self.get(&endpoint).await
    }

    /// Add deploy key
    pub async fn add_deploy_key(
        &self,
        workspace: &str,
        repo_slug: &str,
        key: &str,
        label: &str,
    ) -> ApiResult<crate::models::DeployKey> {
        let endpoint = format!("/repositories/{}/{}/deploy-keys", workspace, repo_slug);
        let body = serde_json::json!({
            "key": key,
            "label": label
        });
        self.post(&endpoint, &body).await
    }

    /// Delete deploy key
    pub async fn delete_deploy_key(
        &self,
        workspace: &str,
        repo_slug: &str,
        key_id: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/deploy-keys/{}",
            workspace, repo_slug, key_id
        );
        self.delete(&endpoint).await
    }

    // ========================================
    // Environment Variables endpoints
    // ========================================

    /// List repository variables
    pub async fn list_repository_variables(
        &self,
        workspace: &str,
        repo_slug: &str,
    ) -> ApiResult<Paginated<crate::models::RepositoryVariable>> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines_config/variables",
            workspace, repo_slug
        );
        self.get(&endpoint).await
    }

    /// Create repository variable
    pub async fn create_repository_variable(
        &self,
        workspace: &str,
        repo_slug: &str,
        key: &str,
        value: &str,
        secured: bool,
    ) -> ApiResult<crate::models::RepositoryVariable> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines_config/variables",
            workspace, repo_slug
        );
        let body = serde_json::json!({
            "key": key,
            "value": value,
            "secured": secured
        });
        self.post(&endpoint, &body).await
    }

    /// Delete repository variable
    pub async fn delete_repository_variable(
        &self,
        workspace: &str,
        repo_slug: &str,
        variable_uuid: &str,
    ) -> ApiResult<()> {
        let endpoint = format!(
            "/repositories/{}/{}/pipelines_config/variables/{}",
            workspace, repo_slug, variable_uuid
        );
        self.delete(&endpoint).await
    }
}
